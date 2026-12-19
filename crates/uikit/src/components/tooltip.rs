//! Gravity [`Tooltip`] — a small text tip shown on hover/focus.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Tooltip/` (`Tooltip.tsx` + `Tooltip.scss`). GPUI renders
//! tooltips natively: any [`gpui::InteractiveElement`] can be given a tooltip with
//! `InteractiveElement::tooltip(build_tooltip)`, where the builder returns an [`AnyView`]. This
//! module provides [`Tooltip`] as the Gravity-styled view for that builder, plus
//! [`Tooltip::attach`] as a one-line convenience.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Button, Tooltip};
//! # fn build() -> impl gpui::IntoElement {
//! Button::new("save").label("Save").tooltip(|window, cx| {
//!     Tooltip::new("Saves the document").build(window, cx)
//! })
//! # }
//! ```
//!
//! Visual tokens: `background-color: base-float`, `box-shadow: float`,
//! `border-radius: 4px`, `padding: 4px 8px`, `max-width: 360px` (Gravity `Tooltip.scss`).
//!
//! Use [`Tooltip::trigger`] for a Gravity tooltip anchored to a child. The GPUI-native
//! `build` and `attach` adapters keep GPUI's own timing and positioning.

use std::{
    cell::RefCell,
    fmt,
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, AnyView, App, Bounds, Context, DispatchPhase, Element, ElementId, FocusHandle,
    GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, IntoElement, LayoutId,
    MouseDownEvent, MouseExitEvent, MouseMoveEvent, ParentElement, Pixels, Point, Render,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Task, Window, div, prelude::*,
    px,
};

use crate::components::hotkey::{Hotkey, HotkeyView};
use crate::components::overlay::{LayerArea, defer_layer, scroll_element_offset, viewport_bounds};
use crate::components::popup::{
    DEFAULT_POPUP_OFFSET, POPUP_OVERFLOW_PADDING, PlacementStrategy, PopupAutoAlignment,
    PopupPlacement, tethered_tooltip_origin,
};
use crate::styling::{h_flex, v_flex};
use crate::theme::{ActiveTheme, Theme, direction, spacing};
use crate::typography::{Text, TextColor, TextStyled, TextVariant};

const OPEN_DELAY: Duration = Duration::from_millis(1000);
const GROUP_DELAY: Duration = Duration::from_millis(300);
const TOOLTIP_LAYER: usize = 35;

/// The size of a [`Tooltip`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TooltipSize {
    /// Compact: `body-2` text and 2px/6px padding (extension).
    S,
    /// Regular: `body-1` text and 4px/8px padding (Gravity default).
    #[default]
    M,
}

impl TooltipSize {
    fn variant(self) -> TextVariant {
        match self {
            Self::S => TextVariant::Body2,
            Self::M => TextVariant::Body1,
        }
    }

    fn padding(self) -> Pixels {
        match self {
            Self::S => px(2.0),
            Self::M => px(4.0),
        }
    }

    fn horizontal_padding(self) -> Pixels {
        match self {
            Self::S => px(6.0),
            Self::M => px(8.0),
        }
    }
}

/// A Gravity-styled tooltip view, ready to be returned from a GPUI tooltip builder.
///
/// Build one out of text and hand it to [`Tooltip::attach`] (or to
/// `InteractiveElement::tooltip` directly via [`Tooltip::build`]).
#[derive(Clone)]
pub struct Tooltip {
    text: SharedString,
    description: Option<SharedString>,
    rich_content: Option<TooltipContent>,
    size: TooltipSize,
    max_width: Pixels,
    view: TooltipView,
}

#[derive(Clone)]
enum TooltipView {
    Default,
    Action { hotkey: Option<SharedString> },
}

type TooltipContent = Rc<dyn Fn() -> AnyElement>;

impl fmt::Debug for Tooltip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tooltip")
            .field("text", &self.text)
            .field("description", &self.description)
            .field("size", &self.size)
            .field("max_width", &self.max_width)
            .finish()
    }
}

impl Tooltip {
    /// A tooltip showing `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            description: None,
            rich_content: None,
            size: TooltipSize::M,
            max_width: px(360.0),
            view: TooltipView::Default,
        }
    }

    /// Builds custom content for the tooltip every time it is rendered.
    pub fn from_content<E: IntoElement>(content: impl Fn() -> E + 'static) -> Self {
        Self {
            rich_content: Some(Rc::new(move || content().into_any_element())),
            ..Self::new("")
        }
    }

    /// An additional secondary line under the main text.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The tooltip size (Gravity has one size; [`TooltipSize::S`] is a compact extension).
    pub fn size(mut self, size: TooltipSize) -> Self {
        self.size = size;
        self
    }

    /// The maximum width of the tooltip (Gravity: `max-width: 360px`).
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = max_width.into();
        self
    }

    /// Creates the view GPUI expects from a tooltip builder.
    pub fn build(self, _window: &mut Window, cx: &mut App) -> AnyView {
        cx.new(|_| self).into()
    }

    /// Attaches this tooltip to a stateful (id-carrying) interactive element.
    ///
    /// GPUI's tooltip API lives on [`StatefulInteractiveElement`], so the element must already
    /// have an [`gpui::ElementId`] (e.g. `div().id("anchor")`). Components with their own
    /// `tooltip` builder (like [`crate::Button`]) take the closure directly:
    /// `Button::new("save").tooltip(|window, cx| Tooltip::new("Save").build(window, cx))`.
    pub fn attach<E>(self, element: E) -> E
    where
        E: StatefulInteractiveElement + 'static,
    {
        let tooltip = self;
        element.tooltip(move |window, cx| tooltip.clone().build(window, cx))
    }
}

impl Render for Tooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.surface(cx.theme(), None, direction(cx).is_rtl())
    }
}

impl Tooltip {
    fn surface(
        &self,
        theme: &Theme,
        viewport_width: Option<Pixels>,
        rtl: bool,
    ) -> gpui::Stateful<gpui::Div> {
        let mut shadows = theme.shadows.float.clone();
        if viewport_width.is_some() {
            // CSS Backgrounds §6.1.2 defines blur radius as twice the Gaussian deviation GPUI uses.
            for shadow in &mut shadows {
                shadow.blur_radius = shadow.blur_radius * 0.5;
            }
        }
        let max_width = viewport_width.map_or(self.max_width, |width| {
            self.max_width
                .min((width - POPUP_OVERFLOW_PADDING * 2.0).max(px(0.0)))
        });
        let panel = h_flex()
            .id("tooltip-surface")
            .role(gpui::Role::Tooltip)
            .when(!self.text.is_empty(), |panel| {
                panel.aria_label(self.text.clone())
            })
            .when_some(self.description.clone(), |panel, description| {
                panel.aria_description(description)
            })
            .when(rtl, |panel| panel.text_right())
            .max_w(max_width)
            .rounded(px(4.0))
            .shadow(shadows)
            .overflow_hidden();
        match &self.view {
            TooltipView::Default => {
                let variant = self.size.variant();
                let content = v_flex()
                    .gap(px(2.0))
                    .text_variant(variant, theme)
                    .text_color(theme.color.text_primary)
                    .child(match &self.rich_content {
                        Some(content) => content(),
                        None if viewport_width.is_some() => Text::new(self.text.clone())
                            .variant(variant)
                            .line_clamp(20)
                            .into_any_element(),
                        None => self.text.clone().into_any_element(),
                    })
                    .when_some(self.description.clone(), |content, description| {
                        content.child(
                            div()
                                .text_variant(TextVariant::Body2, theme)
                                .text_color(TextColor::Secondary.color(theme))
                                .child(description),
                        )
                    });
                panel
                    .px(self.size.horizontal_padding())
                    .py(self.size.padding())
                    .bg(theme.color.base_float)
                    .child(content)
            }
            TooltipView::Action { hotkey } => {
                let heading = h_flex()
                    .when(rtl, |heading| heading.flex_row_reverse())
                    .justify_between()
                    .items_baseline()
                    .gap(spacing::X2)
                    .child(
                        div().min_w_0().child(
                            Text::new(self.text.clone())
                                .color(TextColor::LightPrimary)
                                .line_clamp(20),
                        ),
                    )
                    .when_some(hotkey.clone(), |heading, hotkey| {
                        heading.child(
                            Hotkey::new(hotkey)
                                .view(HotkeyView::Dark)
                                .vertical_padding(px(0.0)),
                        )
                    });
                panel
                    .px(spacing::X3)
                    .py(spacing::X2)
                    .bg(theme.color.base_float_heavy)
                    .child(
                        v_flex().min_w_0().gap(spacing::X1).child(heading).children(
                            self.rich_content
                                .as_ref()
                                .map(|content| {
                                    div()
                                        .text_variant(TextVariant::Body1, theme)
                                        .text_color(TextColor::LightSecondary.color(theme))
                                        .child(content())
                                        .into_any_element()
                                })
                                .or_else(|| {
                                    self.description.clone().map(|description| {
                                        Text::new(description)
                                            .color(TextColor::LightSecondary)
                                            .line_clamp(20)
                                            .into_any_element()
                                    })
                                }),
                        ),
                    )
            }
        }
    }

    /// Wraps a child with Gravity timing, keyboard focus, and anchor-relative positioning.
    pub fn trigger(self, id: impl Into<SharedString>, child: impl IntoElement) -> TooltipTrigger {
        TooltipTrigger {
            id: id.into(),
            tooltip: self,
            child: Some(child.into_any_element()),
            settings: TooltipSettings::default(),
            feedback: None,
            placement: PlacementStrategy::Preferred(PopupPlacement::Bottom),
            offset: DEFAULT_POPUP_OFFSET,
            cross_offset: Pixels::ZERO,
            alignment_offset: None,
        }
    }
}

/// A dark action tooltip with a title, optional description, and keyboard shortcut.
pub struct ActionTooltip {
    tooltip: Tooltip,
}

impl ActionTooltip {
    /// Builds an action tooltip with the given title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        let mut tooltip = Tooltip::new(title);
        tooltip.view = TooltipView::Action { hotkey: None };
        Self { tooltip }
    }

    /// Adds secondary text below the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.tooltip = self.tooltip.description(description);
        self.tooltip.rich_content = None;
        self
    }

    /// Adds rich content below the title.
    pub fn description_element<E: IntoElement>(
        mut self,
        description: impl Fn() -> E + 'static,
    ) -> Self {
        self.tooltip.description = None;
        self.tooltip.rich_content = Some(Rc::new(move || description().into_any_element()));
        self
    }

    /// Adds a shortcut using the same syntax as [`Hotkey`].
    pub fn hotkey(mut self, hotkey: impl Into<SharedString>) -> Self {
        self.tooltip.view = TooltipView::Action {
            hotkey: Some(hotkey.into()),
        };
        self
    }

    /// Wraps the action with a 500 ms open delay and immediate close.
    pub fn trigger(self, id: impl Into<SharedString>, child: impl IntoElement) -> TooltipTrigger {
        self.tooltip
            .trigger(id, child)
            .open_delay(Duration::from_millis(500))
            .close_delay(Duration::ZERO)
    }
}

type Runtime = Rc<RefCell<TooltipRuntime>>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(Default)]
struct DelayGroupState {
    active: Weak<RefCell<TooltipRuntime>>,
    open_members: Vec<Weak<RefCell<TooltipRuntime>>>,
    warm_until: Option<Instant>,
}

/// Shares a hover delay across a row of tooltips within a window.
#[derive(Clone)]
pub struct TooltipDelayGroup {
    state: Rc<RefCell<DelayGroupState>>,
    skip_delay: Duration,
}

impl Default for TooltipDelayGroup {
    fn default() -> Self {
        Self::new(GROUP_DELAY)
    }
}

impl TooltipDelayGroup {
    /// Uses `skipDelay` after the current tooltip closes.
    pub fn new(skip_delay: Duration) -> Self {
        Self {
            state: Rc::new(RefCell::new(DelayGroupState::default())),
            skip_delay,
        }
    }

    fn is_warm(&self, now: Instant) -> bool {
        let state = self.state.borrow();
        state.active.strong_count() > 0 || state.warm_until.is_some_and(|until| until > now)
    }

    fn opened(&self, runtime: &Runtime, window: &mut Window, cx: &mut App) {
        let member = Rc::downgrade(runtime);
        let neighbours = {
            let mut state = self.state.borrow_mut();
            let mut neighbours = Vec::new();
            state.open_members.retain(|other| {
                if Weak::ptr_eq(other, &member) {
                    return false;
                }
                let Some(other) = other.upgrade() else {
                    return false;
                };
                let is_open_here = {
                    let state = other.borrow();
                    state.open
                        && !state.settings.disabled
                        && state
                            .settings
                            .group
                            .as_ref()
                            .is_some_and(|group| Rc::ptr_eq(&group.state, &self.state))
                };
                if is_open_here {
                    neighbours.push(other);
                }
                is_open_here
            });
            state.warm_until = None;
            state.active = member.clone();
            state.open_members.push(member);
            neighbours
        };
        for neighbour in neighbours {
            TooltipRuntime::dismiss(&neighbour, window, cx);
        }
    }

    fn closed(&self, runtime: &Runtime, cx: &App) {
        let member = Rc::downgrade(runtime);
        let mut state = self.state.borrow_mut();
        state
            .open_members
            .retain(|other| other.strong_count() > 0 && !Weak::ptr_eq(other, &member));
        if Weak::ptr_eq(&state.active, &member) {
            state.active = Weak::new();
            state.warm_until = cx.background_executor().now().checked_add(self.skip_delay);
        }
    }
}

#[derive(Clone)]
struct TooltipSettings {
    open_delay: Duration,
    close_delay: Duration,
    rest: Duration,
    focus_only: bool,
    hover_only: bool,
    disabled: bool,
    controlled_open: Option<bool>,
    group: Option<TooltipDelayGroup>,
    on_open_change: Option<OpenChangeHandler>,
}

impl Default for TooltipSettings {
    fn default() -> Self {
        Self {
            open_delay: OPEN_DELAY,
            close_delay: Duration::ZERO,
            rest: Duration::ZERO,
            focus_only: false,
            hover_only: false,
            disabled: false,
            controlled_open: None,
            group: None,
            on_open_change: None,
        }
    }
}

/// An anchor for Gravity-style tooltips. Focus stays on the child.
pub struct TooltipTrigger {
    id: SharedString,
    tooltip: Tooltip,
    child: Option<AnyElement>,
    settings: TooltipSettings,
    feedback: Option<(u64, bool)>,
    placement: PlacementStrategy,
    offset: Pixels,
    cross_offset: Pixels,
    alignment_offset: Option<Pixels>,
}

impl TooltipTrigger {
    /// Places the tip relative to its child (`placement`, default bottom).
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = PlacementStrategy::Preferred(placement);
        self
    }

    /// Tries placements in order. An empty list restores the default placement.
    pub fn placements(mut self, placements: impl IntoIterator<Item = PopupPlacement>) -> Self {
        let placements: Vec<_> = placements.into_iter().collect();
        self.placement = if placements.is_empty() {
            PlacementStrategy::Preferred(PopupPlacement::Bottom)
        } else {
            PlacementStrategy::Ordered(placements)
        };
        self
    }

    /// Chooses the side with the most space using the given alignment preference.
    pub fn auto_placement(mut self, alignment: PopupAutoAlignment) -> Self {
        self.placement = PlacementStrategy::Automatic(alignment);
        self
    }

    /// Sets the gap between the anchor and its tip (`offset`, default 4px).
    pub fn offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.offset = offset.into();
        self
    }

    /// Offsets the tooltip along the anchor's edge.
    pub fn cross_offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.cross_offset = offset.into();
        self
    }

    /// Overrides the cross offset for start/end placements, moving inward from the aligned edge.
    pub fn alignment_offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.alignment_offset = Some(offset.into());
        self
    }

    /// Controls whether the tooltip is open. Use `on_open_change` to respond to interactions.
    pub fn open(mut self, open: bool) -> Self {
        self.settings.controlled_open = Some(open);
        self
    }

    /// Delay for hover; keyboard focus still opens immediately.
    pub fn open_delay(mut self, delay: Duration) -> Self {
        self.settings.open_delay = delay;
        self
    }

    /// Delay after the pointer leaves the anchor.
    pub fn close_delay(mut self, delay: Duration) -> Self {
        self.settings.close_delay = delay;
        self
    }

    /// Opens once the cursor rests for this duration, or when the open delay elapses.
    pub fn rest(mut self, duration: Duration) -> Self {
        self.settings.rest = duration;
        self
    }

    /// Restricts the trigger to keyboard or programmatic focus.
    pub fn focus_only(mut self, focus_only: bool) -> Self {
        self.settings.focus_only = focus_only;
        self
    }

    pub(crate) fn hover_only(mut self) -> Self {
        self.settings.hover_only = true;
        self
    }

    /// Suppresses the tip without disabling the child.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.settings.disabled = disabled;
        self
    }

    /// Shares a delay group with other tooltip anchors.
    pub fn delay_group(mut self, group: TooltipDelayGroup) -> Self {
        self.settings.group = Some(group);
        self
    }

    pub(crate) fn copy_feedback(mut self, generation: u64, expired: bool) -> Self {
        self.feedback = Some((generation, expired));
        self
    }

    /// Reports visibility changes caused by interactions.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.settings.on_open_change = Some(Rc::new(handler));
        self
    }
}

struct TooltipRuntime {
    settings: TooltipSettings,
    focus_handle: FocusHandle,
    subscriptions: Vec<Subscription>,
    pointer_focus: bool,
    hover_since: Option<Instant>,
    hover_position: Option<Point<Pixels>>,
    floating_hovered: bool,
    focus_triggered: bool,
    dismissed: bool,
    feedback: Option<(u64, bool)>,
    feedback_suppressed: bool,
    open: bool,
    last_scroll_offset: Option<Point<Pixels>>,
    timer: Option<Task<()>>,
}

impl TooltipRuntime {
    fn new(settings: TooltipSettings, cx: &App) -> Self {
        Self {
            settings,
            focus_handle: cx.focus_handle(),
            subscriptions: Vec::new(),
            pointer_focus: false,
            hover_since: None,
            hover_position: None,
            floating_hovered: false,
            focus_triggered: false,
            dismissed: false,
            feedback: None,
            feedback_suppressed: false,
            open: false,
            last_scroll_offset: None,
            timer: None,
        }
    }

    fn wants_open(&self) -> bool {
        !self.settings.disabled
            && !self.dismissed
            && !self.feedback_suppressed
            && (self.focus_triggered
                || (!self.settings.focus_only
                    && (self.hover_since.is_some() || self.floating_hovered)))
    }

    fn open_delay(&self, now: Instant) -> Duration {
        if self.focus_triggered
            || self
                .settings
                .group
                .as_ref()
                .is_some_and(|group| group.is_warm(now))
        {
            return Duration::ZERO;
        }
        let elapsed = self.hover_since.map_or(Duration::ZERO, |since| now - since);
        let mut delay = self.settings.open_delay.saturating_sub(elapsed);
        if !self.settings.rest.is_zero() {
            delay = if self.settings.open_delay.is_zero() {
                self.settings.rest
            } else {
                delay.min(self.settings.rest)
            };
        }
        delay
    }

    fn set_open(runtime: &Runtime, open: bool, window: &mut Window, cx: &mut App) {
        let (group, handler) = {
            let mut state = runtime.borrow_mut();
            if state.open == open {
                return;
            }
            let group = if state.settings.controlled_open.is_none() {
                state.open = open;
                if !open {
                    state.floating_hovered = false;
                }
                state.settings.group.clone()
            } else {
                None
            };
            (group, state.settings.on_open_change.clone())
        };
        if let Some(group) = group {
            if open {
                group.opened(runtime, window, cx);
            } else {
                group.closed(runtime, cx);
            }
        }
        if let Some(handler) = handler {
            handler(open, window, cx);
        }
        window.refresh();
    }

    fn reconcile(runtime: &Runtime, window: &mut Window, cx: &mut App, immediately: bool) {
        let (open, delay) = {
            let mut state = runtime.borrow_mut();
            let open = state.wants_open();
            state.timer = None;
            if state.open == open {
                return;
            }
            let delay = if immediately {
                Duration::ZERO
            } else if open {
                state.open_delay(cx.background_executor().now())
            } else {
                state.settings.close_delay
            };
            (open, delay)
        };
        if delay.is_zero() {
            Self::set_open(runtime, open, window, cx);
        } else {
            let weak = Rc::downgrade(runtime);
            runtime.borrow_mut().timer = Some(window.spawn(cx, async move |cx| {
                cx.background_executor().timer(delay).await;
                let _ = cx.update(|window, cx| {
                    if let Some(runtime) = weak.upgrade() {
                        let wants_open = runtime.borrow().wants_open();
                        if wants_open == open {
                            Self::set_open(&runtime, open, window, cx);
                        }
                    }
                });
            }));
        }
    }

    fn dismiss(runtime: &Runtime, window: &mut Window, cx: &mut App) {
        {
            let mut state = runtime.borrow_mut();
            state.focus_triggered = false;
            state.dismissed = true;
        }
        Self::reconcile(runtime, window, cx, true);
    }

    fn subscribe(runtime: &Runtime, window: &mut Window, cx: &mut App) {
        let focus = runtime.borrow().focus_handle.clone();
        let weak = Rc::downgrade(runtime);
        let focus_in = window.on_focus_in(&focus, cx, move |window, cx| {
            if let Some(runtime) = weak.upgrade() {
                {
                    let mut state = runtime.borrow_mut();
                    if state.pointer_focus || state.settings.hover_only {
                        return;
                    }
                    state.focus_triggered = true;
                    state.dismissed = false;
                    state.feedback_suppressed = false;
                }
                window.defer(cx, move |window, cx| {
                    Self::reconcile(&runtime, window, cx, true)
                });
            }
        });
        let weak = Rc::downgrade(runtime);
        let focus_out = window.on_focus_out(&focus, cx, move |_, window, cx| {
            if let Some(runtime) = weak.upgrade() {
                let hover_only = {
                    let mut state = runtime.borrow_mut();
                    state.pointer_focus = false;
                    state.settings.hover_only
                };
                if !hover_only {
                    window.defer(cx, move |window, cx| Self::dismiss(&runtime, window, cx));
                }
            }
        });
        let window_id = window.window_handle();
        let weak = Rc::downgrade(runtime);
        let escape = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() != window_id {
                return;
            }
            if let Some(runtime) = weak.upgrade() {
                let open = {
                    let mut state = runtime.borrow_mut();
                    state.pointer_focus = false;
                    state.open
                };
                if open && event.keystroke.key == "escape" && !event.keystroke.modifiers.modified()
                {
                    Self::dismiss(&runtime, window, cx);
                    cx.stop_propagation();
                }
            }
        });
        runtime.borrow_mut().subscriptions = vec![focus_in, focus_out, escape];
    }
}

#[doc(hidden)]
pub struct TooltipLayout {
    runtime: Runtime,
    anchor: AnyElement,
    surface: Option<(AnyElement, LayoutId)>,
}

#[doc(hidden)]
pub struct TooltipHitboxes {
    anchor: Hitbox,
    surface: Option<LayerArea>,
}

impl Element for TooltipTrigger {
    type RequestLayoutState = TooltipLayout;
    type PrepaintState = TooltipHitboxes;

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(self.id.clone()))
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, TooltipLayout) {
        let runtime = window.with_optional_element_state::<Runtime, _>(id, |previous, _| {
            let runtime = previous.flatten().unwrap_or_else(|| {
                Rc::new(RefCell::new(TooltipRuntime::new(self.settings.clone(), cx)))
            });
            (runtime.clone(), Some(runtime))
        });
        if runtime.borrow().subscriptions.is_empty() {
            TooltipRuntime::subscribe(&runtime, window, cx);
        }
        let (feedback_changed, group_update) = {
            let mut state = runtime.borrow_mut();
            state.settings = self.settings.clone();
            let group_update = self
                .settings
                .controlled_open
                .map(|open| open && !self.settings.disabled)
                .filter(|open| *open != state.open)
                .and_then(|open| {
                    state.open = open;
                    state.timer = None;
                    if !open {
                        state.floating_hovered = false;
                    }
                    state.settings.group.clone().map(|group| (group, open))
                });
            let feedback_changed = state.feedback != self.feedback;
            if feedback_changed {
                state.feedback = self.feedback;
                state.feedback_suppressed = self.feedback.is_some_and(|(_, expired)| expired);
            }
            (feedback_changed, group_update)
        };
        if let Some((group, open)) = group_update {
            let runtime = runtime.clone();
            window.defer(cx, move |window, cx| {
                if open {
                    group.opened(&runtime, window, cx);
                } else {
                    group.closed(&runtime, cx);
                }
            });
        }
        if feedback_changed && !self.settings.disabled {
            let runtime = runtime.clone();
            let expired = self.feedback.is_some_and(|(_, expired)| expired);
            window.defer(cx, move |window, cx| {
                TooltipRuntime::reconcile(&runtime, window, cx, expired);
            });
        }
        if self.settings.disabled {
            let mut state = runtime.borrow_mut();
            state.timer = None;
            state.hover_since = None;
            state.hover_position = None;
            state.floating_hovered = false;
            state.open = false;
            if let Some(group) = state.settings.group.as_ref() {
                group.closed(&runtime, cx);
            }
        }
        let mut anchor = self.child.take().unwrap();
        let anchor_layout = anchor.request_layout(window, cx);
        let show_surface = {
            let state = runtime.borrow();
            state.open && !state.feedback_suppressed
        };
        let surface = show_surface.then(|| {
            let mut panel = self
                .tooltip
                .surface(
                    cx.theme(),
                    Some(window.viewport_size().width),
                    direction(cx).is_rtl(),
                )
                .into_any_element();
            let layout = panel.request_layout(window, cx);
            (panel, layout)
        });
        (
            anchor_layout,
            TooltipLayout {
                runtime,
                anchor,
                surface,
            },
        )
    }

    fn prepaint(
        &mut self,
        source: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut TooltipLayout,
        window: &mut Window,
        cx: &mut App,
    ) -> TooltipHitboxes {
        window.set_focus_handle(&layout.runtime.borrow().focus_handle, cx);
        layout.anchor.prepaint(window, cx);
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let offset = scroll_element_offset(window);
        let (scrolled, controlled) = {
            let mut state = layout.runtime.borrow_mut();
            let watching_scroll =
                layout.surface.is_some() || (state.hover_since.is_some() && !state.dismissed);
            let previous = state.last_scroll_offset.replace(offset);
            (
                watching_scroll && previous.is_some_and(|previous| previous != offset),
                state.settings.controlled_open.is_some(),
            )
        };
        if scrolled {
            let runtime = layout.runtime.clone();
            window.defer(cx, move |window, cx| {
                TooltipRuntime::dismiss(&runtime, window, cx);
            });
            if !controlled {
                layout.surface = None;
            }
        }
        let surface = layout.surface.take().map(|(panel, id)| {
            let viewport = viewport_bounds(window);
            window.compute_layout(id, viewport.size.into(), cx);
            let panel_bounds = window.layout_bounds(id);
            let origin = tethered_tooltip_origin(
                &self.placement,
                bounds,
                panel_bounds.size,
                viewport,
                self.offset,
                (self.cross_offset, self.alignment_offset),
                direction(cx),
            );
            defer_layer(
                panel,
                source.unwrap(),
                Bounds {
                    origin,
                    size: panel_bounds.size,
                },
                origin - panel_bounds.origin + window.element_offset(),
                TOOLTIP_LAYER,
                window,
                cx,
            )
        });
        TooltipHitboxes {
            anchor: hitbox,
            surface,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        layout: &mut TooltipLayout,
        hitbox: &mut TooltipHitboxes,
        window: &mut Window,
        cx: &mut App,
    ) {
        layout.anchor.paint(window, cx);
        let runtime = layout.runtime.clone();
        let anchor = hitbox.anchor.clone();
        let surface = hitbox.surface.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let dragging = cx.has_active_drag();
            let hovered = !dragging && anchor.is_hovered(window);
            {
                let mut state = runtime.borrow_mut();
                if state.settings.disabled || state.settings.focus_only {
                    return;
                }
                let in_surface = !state.settings.close_delay.is_zero()
                    && state.open
                    && !dragging
                    && surface
                        .as_ref()
                        .is_some_and(|area| area.contains(event.position));
                let floating_changed = state.floating_hovered != in_surface;
                state.floating_hovered = in_surface;
                let prior_position =
                    std::mem::replace(&mut state.hover_position, hovered.then_some(event.position));
                if state.hover_since.is_some() == hovered {
                    if !floating_changed
                        && (!hovered
                            || state.open
                            || state.settings.rest.is_zero()
                            || prior_position.is_some_and(|prior| {
                                let sx = f32::from(event.position.x - prior.x);
                                let sy = f32::from(event.position.y - prior.y);
                                sx * sx + sy * sy < 2.0
                            }))
                    {
                        return;
                    }
                } else {
                    state.hover_since = hovered.then(|| cx.background_executor().now());
                    if hovered {
                        state.dismissed = false;
                        state.feedback_suppressed = false;
                    } else {
                        state.focus_triggered = false;
                    }
                }
            }
            TooltipRuntime::reconcile(&runtime, window, cx, false);
        });
        let runtime = layout.runtime.clone();
        let anchor = hitbox.anchor.clone();
        window.on_mouse_event(move |_: &MouseDownEvent, phase, window, _| {
            if phase == DispatchPhase::Capture && anchor.is_hovered(window) {
                runtime.borrow_mut().pointer_focus = true;
            }
        });
        let runtime = layout.runtime.clone();
        window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture {
                let hovered = {
                    let mut state = runtime.borrow_mut();
                    state.hover_position = None;
                    let floating = std::mem::take(&mut state.floating_hovered);
                    let left_anchor = state.hover_since.take().is_some();
                    if left_anchor {
                        state.focus_triggered = false;
                    }
                    left_anchor || floating
                };
                if hovered {
                    TooltipRuntime::reconcile(&runtime, window, cx, false);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;
    use gpui::{point, size};

    fn hover(cx: &mut gpui::VisualTestContext, x: f32, ms: u64) {
        cx.simulate_mouse_move(point(px(x), px(30.)), None, Default::default());
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
    }

    #[gpui::test]
    fn tooltip_group_reuses_then_expires_the_hover_delay(cx: &mut gpui::TestAppContext) {
        #[derive(Default)]
        struct Toolbar {
            group: TooltipDelayGroup,
            events: Rc<RefCell<Vec<(&'static str, bool)>>>,
        }
        impl Render for Toolbar {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                h_flex().children(["Edit", "Delete"].map(|label| {
                    let events = self.events.clone();
                    Tooltip::new(label)
                        .trigger(label, div().size(px(60.)))
                        .delay_group(self.group.clone())
                        .on_open_change(move |open, _, _| events.borrow_mut().push((label, open)))
                }))
            }
        }
        cx.update(crate::init);
        let (toolbar, cx) = cx.add_window_view(|_, _| Toolbar::default());
        let events = cx.read(|cx| toolbar.read(cx).events.clone());
        hover(cx, 30., 999);
        assert!(events.borrow().is_empty());
        hover(cx, 30., 1);
        assert_eq!(*events.borrow(), [("Edit", true)]);
        hover(cx, 160., 299);
        hover(cx, 90., 0);
        assert_eq!(
            *events.borrow(),
            [("Edit", true), ("Edit", false), ("Delete", true)]
        );
        hover(cx, 160., 301);
        hover(cx, 30., 999);
        assert_eq!(events.borrow().last(), Some(&("Delete", false)));
        hover(cx, 30., 1);
        assert_eq!(events.borrow().last(), Some(&("Edit", true)));
        cx.simulate_keystrokes("escape");
        hover(cx, 31., 1100);
        assert_eq!(events.borrow().last(), Some(&("Edit", false)));
    }

    #[gpui::test]
    fn tooltip_scroll_cancels_pending_hover(cx: &mut gpui::TestAppContext) {
        #[derive(Default)]
        struct Page {
            scroll: gpui::ScrollHandle,
            events: Rc<RefCell<Vec<bool>>>,
        }
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let events = self.events.clone();
                div()
                    .id("viewport")
                    .size(px(200.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        Tooltip::new("Details")
                            .trigger("details", div().size(px(100.)))
                            .on_open_change(move |open, _, _| events.borrow_mut().push(open)),
                    )
                    .child(div().h(px(400.)))
            }
        }
        cx.update(crate::init);
        let (page, cx) = cx.add_window_view(|_, _| Page::default());
        let events = cx.read(|cx| page.read(cx).events.clone());
        let scroll = |cx: &mut gpui::VisualTestContext, y: f32| {
            cx.update(|window, cx| {
                page.read(cx).scroll.set_offset(point(px(0.), px(y)));
                window.refresh();
            });
            cx.run_until_parked();
        };
        hover(cx, 40., 500);
        scroll(cx, -10.);
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
        assert!(events.borrow().is_empty());
        hover(cx, 150., 0);
        hover(cx, 40., 1000);
        assert_eq!(*events.borrow(), [true]);
        scroll(cx, -20.);
        assert_eq!(*events.borrow(), [true, false]);
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn tooltip_keyboard_focus_and_dismissal(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                h_flex()
                    .child(
                        Tooltip::new("Keyboard help")
                            .description("More details")
                            .trigger("keyboard", crate::Button::new("first").label("Help"))
                            .focus_only(true),
                    )
                    .child(
                        Tooltip::new("Hidden")
                            .trigger("disabled", crate::Button::new("second").label("Other"))
                            .disabled(true),
                    )
                    .child(
                        ActionTooltip::new("Save changes")
                            .hotkey("mod+s")
                            .trigger("action", crate::Button::new("third").label("Save")),
                    )
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.simulate_accessibility_activation();
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        let tree = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, _| window.debug_a11y_tree_json())
                .unwrap()
        };
        let role = r#""role": "Tooltip""#;
        let anchor = point(px(15.), px(12.));
        cx.simulate_mouse_move(anchor, None, Default::default());
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(1200));
        assert!(!tree(cx).contains(role));
        cx.simulate_click(anchor, Default::default());
        assert!(!tree(cx).contains(role));
        cx.update(|window, cx| window.blur(cx));
        cx.run_until_parked();
        cx.update(|window, cx| window.focus_next(cx));
        let help = tree(cx);
        assert!(help.contains(role), "{help}");
        assert!(help.contains(r#""label": "Keyboard help""#));
        assert!(help.contains(r#""description": "More details""#));
        cx.simulate_keystrokes("escape");
        assert!(!tree(cx).contains(role));
        cx.update(|window, cx| window.focus_next(cx));
        assert!(!tree(cx).contains(role));
        cx.update(|window, cx| window.focus_next(cx));
        assert!(tree(cx).contains(r#""label": "Save changes""#));
        cx.update(|window, cx| window.blur(cx));
        assert!(!tree(cx).contains(role));
    }

    #[test]
    fn sizes_use_gravity_typography() {
        let theme = Theme::light();
        assert_eq!(TooltipSize::M.variant(), TextVariant::Body1);
        assert_eq!(TooltipSize::S.variant(), TextVariant::Body2);
        assert_eq!(TooltipSize::M.padding(), crate::theme::spacing::X1);
        assert_eq!(
            TooltipSize::M.horizontal_padding(),
            crate::theme::spacing::X2
        );
        // Sanity check: both variants exist in the generated scale.
        let _ = TextVariant::Body1.metrics(&theme);
    }

    #[test]
    fn placement_flips_near_the_bottom_edge() {
        let anchor = Bounds::new(point(px(140.0), px(149.0)), size(px(70.0), px(28.0)));
        let viewport = Bounds::new(Point::default(), size(px(320.0), px(180.0)));
        let origin = tethered_tooltip_origin(
            &PlacementStrategy::Preferred(PopupPlacement::Bottom),
            anchor,
            size(px(62.0), px(28.0)),
            viewport,
            px(4.0),
            (Pixels::ZERO, None),
            crate::Direction::Ltr,
        );
        assert_eq!(origin, point(px(144.0), px(117.0)));
    }

    #[test]
    fn ordered_fallbacks_recompute_the_alignment_axis_offset() {
        let anchor = Bounds::new(point(px(160.0), px(149.0)), size(px(70.0), px(28.0)));
        let viewport = Bounds::new(Point::default(), size(px(320.0), px(180.0)));
        let origin = tethered_tooltip_origin(
            &PlacementStrategy::Ordered(vec![PopupPlacement::BottomStart, PopupPlacement::LeftEnd]),
            anchor,
            size(px(62.0), px(28.0)),
            viewport,
            px(4.0),
            (px(2.0), Some(px(9.0))),
            crate::Direction::Ltr,
        );
        assert_eq!(origin, point(px(94.0), px(140.0)));
    }
}
