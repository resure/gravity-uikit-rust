//! Gravity [`Popover`] — a floating panel attached to a trigger.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Popover/` (`Popover.tsx`), which composes `Popup` with
//! trigger interactions. [`Popover`] accepts controlled or internal visibility and renders a trigger that
//! anchors the panel, and uses
//! [`crate::Popup`] for the floating panel itself.
//!
//! # Public API
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Button, Popover, Text};
//! # fn build() -> impl gpui::IntoElement {
//! Popover::new("user-card")
//!     .trigger_button(Button::new("open").label("Open"))
//!     .content(|_window, _cx| {
//!         gpui::div().p(gpui::px(10.0)).child(Text::new("Popover content")).into_any_element()
//!     })
//!     .arrow(true)
//!     .default_open(true)
//! # }
//! ```
//!
//! Interaction parity: clicking the trigger toggles the popover, a click outside or Escape
//! dismisses it, and the panel occludes clicks so interacting with its content does not close
//! it. The content uses a window-level layer by default. [`Popover::inline`] keeps it inside
//! the trigger's scrolling and clipping ancestors.
//!
//! # Deviations from the web component
//!
//! * Use [`PopoverTrigger::All`] for Gravity hover and keyboard interaction.
//!   The existing builder defaults to click activation.
//! * Click and keyboard activation take panel focus by default and restore it on close. Use
//!   [`Popover::modal`] to keep Tab inside the panel and its owned overlays.
//! * The window is the portal container for deferred content.

use std::{fmt, rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Context, ElementId, Entity, FocusHandle, IntoElement, MouseButton,
    ParentElement, Pixels, Point, RenderOnce, SharedString, Subscription, Task, Window, div,
    prelude::*,
};

use crate::components::overlay::{OverlayFocusReturn, is_escape};
use crate::components::popup::{
    DEFAULT_POPUP_OFFSET, POPUP_OVERFLOW_PADDING, PlacementStrategy, Popup, PopupAutoAlignment,
    PopupHover, PopupPlacement,
};

type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(Clone, Copy, Default, PartialEq)]
enum OpenOrigin {
    #[default]
    Programmatic,
    Hover,
    Activation,
}

#[derive(Clone, Copy)]
struct HoverDelays {
    open: Duration,
    close: Duration,
    rest: Duration,
}

impl Default for HoverDelays {
    fn default() -> Self {
        Self {
            open: Duration::from_millis(500),
            close: Duration::from_millis(250),
            rest: Duration::ZERO,
        }
    }
}

enum HoverTimer {
    Delay,
    Rest,
}

#[derive(Default)]
struct PopoverState {
    open: bool,
    controlled: bool,
    origin: OpenOrigin,
    requested_origin: Option<OpenOrigin>,
    hovered: bool,
    dismissed: bool,
    delay_timer: Option<Task<()>>,
    rest_timer: Option<Task<()>>,
    last_anchor_position: Option<Point<Pixels>>,
    escape: Option<Subscription>,
    on_open_change: Option<OpenChangeHandler>,
}

impl PopoverState {
    fn sync(
        &mut self,
        open: Option<bool>,
        hover_enabled: bool,
        handler: Option<OpenChangeHandler>,
    ) {
        self.controlled = open.is_some();
        self.on_open_change = handler;
        let origin = self.requested_origin.take();
        if let Some(open) = open
            && self.open != open
        {
            self.set_open(open, origin.unwrap_or_default());
        }
        if !hover_enabled {
            self.hovered = false;
            self.dismissed = false;
            self.last_anchor_position = None;
            self.escape = None;
            self.cancel_timers();
            if !self.controlled && self.origin == OpenOrigin::Hover {
                self.open = false;
            }
        }
    }

    fn cancel_timers(&mut self) {
        self.delay_timer = None;
        self.rest_timer = None;
    }

    fn set_open(&mut self, open: bool, origin: OpenOrigin) {
        self.cancel_timers();
        self.open = open;
        self.origin = if open {
            origin
        } else {
            OpenOrigin::Programmatic
        };
        self.dismissed = !open && self.hovered;
    }

    fn activate(state: &Entity<Self>, toggle: bool, window: &mut Window, cx: &mut App) {
        let current = state.read(cx);
        let open = !current.open || !toggle || current.origin == OpenOrigin::Hover;
        Self::request(state, open, OpenOrigin::Activation, window, cx);
    }

    fn request(
        state: &Entity<Self>,
        open: bool,
        origin: OpenOrigin,
        window: &mut Window,
        cx: &mut App,
    ) {
        let handler = state.update(cx, |state, cx| {
            if state.open == open {
                if open && origin == OpenOrigin::Activation && state.origin != origin {
                    state.origin = origin;
                    state.cancel_timers();
                    cx.notify();
                }
                return None;
            }
            if state.controlled {
                state.requested_origin = open.then_some(origin);
                if origin != OpenOrigin::Hover {
                    state.cancel_timers();
                }
            } else {
                state.set_open(open, origin);
            }
            cx.notify();
            state.on_open_change.clone()
        });
        if let Some(handler) = handler {
            handler(open, window, cx);
        }
    }

    fn hover(
        state: &Entity<Self>,
        pointer: PopupHover,
        delays: HoverDelays,
        window: &mut Window,
        cx: &mut App,
    ) {
        let hovered = pointer.hovered;
        let immediate = state.update(cx, |state, cx| {
            let entered_or_left = state.hovered != hovered;
            if entered_or_left {
                state.hovered = hovered;
                state.last_anchor_position = None;
                state.cancel_timers();
                if !hovered {
                    state.dismissed = false;
                }
            }
            if state.origin == OpenOrigin::Activation || state.dismissed || state.open == hovered {
                return false;
            }
            if !delays.rest.is_zero()
                && let Some(position) = pointer.anchor_position
                && state
                    .last_anchor_position
                    .replace(position)
                    .is_none_or(|previous| {
                        let movement = position - previous;
                        f32::from(movement.x).powi(2) + f32::from(movement.y).powi(2) >= 2.0
                    })
            {
                state.rest_timer = Some(Self::wait_for(
                    HoverTimer::Rest,
                    true,
                    delays.rest,
                    window,
                    cx,
                ));
            }
            if !entered_or_left {
                return false;
            }
            let delay = if hovered { delays.open } else { delays.close };
            if delay.is_zero() {
                return !hovered || delays.rest.is_zero();
            }
            state.delay_timer = Some(Self::wait_for(
                HoverTimer::Delay,
                hovered,
                delay,
                window,
                cx,
            ));
            false
        });
        if immediate {
            Self::request(state, hovered, OpenOrigin::Hover, window, cx);
        }
    }

    fn wait_for(
        timer: HoverTimer,
        open: bool,
        delay: Duration,
        window: &Window,
        cx: &Context<Self>,
    ) -> Task<()> {
        cx.spawn_in(window, async move |state, cx| {
            cx.background_executor().timer(delay).await;
            let _ = cx.update(|window, cx| {
                if let Some(state) = state.upgrade() {
                    let ready = state.update(cx, |state, _| {
                        match timer {
                            HoverTimer::Delay => state.delay_timer = None,
                            HoverTimer::Rest => state.rest_timer = None,
                        }
                        state.hovered == open
                            && !state.dismissed
                            && state.origin != OpenOrigin::Activation
                    });
                    if ready {
                        Self::request(&state, open, OpenOrigin::Hover, window, cx);
                    }
                }
            });
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopoverTrigger {
    /// Mouse click or keyboard activation.
    #[default]
    Click,
    /// Pointer hover or keyboard activation, matching Gravity's `trigger="all"`.
    All,
}

type ContentBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;

enum Anchor {
    Custom(AnyElement),
    Button(Box<crate::Button>),
}

/// A click-toggled popup: trigger + content, ported from Gravity's `Popover`.
#[derive(IntoElement)]
pub struct Popover {
    id: SharedString,
    accessibility_label: Option<SharedString>,
    trigger: Option<Anchor>,
    content: Option<ContentBuilder>,
    placement: PlacementStrategy,
    offset: gpui::Point<gpui::Pixels>,
    gap: gpui::Pixels,
    arrow: bool,
    trigger_mode: PopoverTrigger,
    click_after_release: bool,
    hover_delays: HoverDelays,
    toggle: bool,
    open: Option<bool>,
    on_open_change: Option<OpenChangeHandler>,
    safe_polygon: bool,
    modal: bool,
    inline: bool,
    initial_focus: Option<FocusHandle>,
    return_focus: OverlayFocusReturn,
    default_open: bool,
    disabled: bool,
    focus_on_activation: bool,
    tab_after_trigger: bool,
    keep_mounted: bool,
    width: Option<gpui::Pixels>,
    max_width: Option<gpui::Pixels>,
}

impl fmt::Debug for Popover {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Popover")
            .field("id", &self.id)
            .field("placement", &self.placement)
            .field("arrow", &self.arrow)
            .field("default_open", &self.default_open)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Popover {
    /// A popover with the given `id` (used for the internal open state and element ids).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            accessibility_label: None,
            trigger: None,
            content: None,
            placement: PlacementStrategy::Preferred(PopupPlacement::BottomStart),
            offset: gpui::Point::default(),
            gap: DEFAULT_POPUP_OFFSET,
            arrow: false,
            trigger_mode: PopoverTrigger::Click,
            click_after_release: false,
            hover_delays: HoverDelays::default(),
            toggle: true,
            open: None,
            on_open_change: None,
            safe_polygon: false,
            modal: false,
            inline: false,
            initial_focus: None,
            return_focus: OverlayFocusReturn::Previous,
            default_open: false,
            disabled: false,
            focus_on_activation: true,
            tab_after_trigger: false,
            keep_mounted: false,
            width: None,
            max_width: None,
        }
    }

    /// The element that toggles the popover and anchors the floating panel.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(Anchor::Custom(trigger.into_any_element()));
        self
    }

    pub fn trigger_button(mut self, button: crate::Button) -> Self {
        self.trigger = Some(Anchor::Button(Box::new(button)));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Selects click or hover and keyboard activation.
    pub fn trigger_mode(mut self, mode: PopoverTrigger) -> Self {
        self.trigger_mode = mode;
        self
    }

    /// Toggle on a completed pointer click instead of on mouse down.
    pub fn click_after_release(mut self) -> Self {
        self.click_after_release = true;
        self
    }

    /// Delay before opening on hover (default 500 ms).
    pub fn open_delay(mut self, delay: Duration) -> Self {
        self.hover_delays.open = delay;
        self
    }

    /// Delay before closing when the pointer leaves the trigger and panel (default 250 ms).
    pub fn close_delay(mut self, delay: Duration) -> Self {
        self.hover_delays.close = delay;
        self
    }

    /// Opens after the pointer rests for this duration. An open delay can still open it first.
    pub fn rest(mut self, duration: Duration) -> Self {
        self.hover_delays.rest = duration;
        self
    }

    /// Whether activating the trigger again closes an open popover (default true).
    pub fn toggle(mut self, toggle: bool) -> Self {
        self.toggle = toggle;
        self
    }

    /// Sets controlled visibility. Update this value in response to visibility requests.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Reports visibility requests from hover, trigger activation, and dismissal.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Keeps a hover popover open while the pointer travels toward the panel (Gravity `enableSafePolygon`).
    pub fn enable_safe_polygon(mut self, enabled: bool) -> Self {
        self.safe_polygon = enabled;
        self
    }

    /// Keeps Tab focus inside the popover and its owned overlays.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Keeps the panel within the trigger's ancestor clip (Gravity `disablePortal`).
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    /// Focuses a specific child when opening.
    pub fn initial_focus(mut self, handle: FocusHandle) -> Self {
        self.initial_focus = Some(handle);
        self
    }

    /// Whether activation moves focus to a non-modal panel when no initial focus is set.
    pub fn focus_on_activation(mut self, focus_on_activation: bool) -> Self {
        self.focus_on_activation = focus_on_activation;
        self
    }

    /// Place non-modal popup controls after the trigger in the Tab order.
    pub fn tab_after_trigger(mut self, enabled: bool) -> Self {
        self.tab_after_trigger = enabled;
        self
    }

    /// Restores focus to a specific element on close.
    pub fn return_focus(mut self, handle: FocusHandle) -> Self {
        self.return_focus = OverlayFocusReturn::Target(handle);
        self
    }

    /// Set to `false` to skip focus restoration on close (Gravity `returnFocus={false}`).
    pub fn restore_focus(mut self, enabled: bool) -> Self {
        self.return_focus = OverlayFocusReturn::restore_previous(enabled);
        self
    }

    /// Preserve keyed state in the panel while it is closed.
    pub fn keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    /// The popover content.
    pub fn content(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content = Some(Rc::new(builder));
        self
    }

    /// A floating-ui placement (default [`PopupPlacement::BottomStart`]).
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = PlacementStrategy::Preferred(placement);
        self
    }

    /// Gravity's ordered placement list. An empty list restores `BottomStart`.
    pub fn placements(mut self, placements: impl IntoIterator<Item = PopupPlacement>) -> Self {
        self.placement = PlacementStrategy::ordered(placements, PopupPlacement::BottomStart);
        self
    }

    /// Gravity's `auto`, `auto-start` and `auto-end` placement modes.
    pub fn auto_placement(mut self, alignment: PopupAutoAlignment) -> Self {
        self.placement = PlacementStrategy::Automatic(alignment);
        self
    }

    /// An additional screen-space offset (the Gravity 4px gap is applied automatically).
    pub fn offset(mut self, offset: gpui::Point<gpui::Pixels>) -> Self {
        self.offset = offset;
        self
    }

    /// Sets the anchor-to-panel gap along the resolved side.
    pub fn gap(mut self, gap: gpui::Pixels) -> Self {
        self.gap = gap;
        self
    }

    /// Render the popup arrow.
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    /// Start with the popover open (only applied on the first render).
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// A disabled popover never opens.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A fixed panel width.
    pub fn width(mut self, width: impl Into<gpui::Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// A maximum panel width.
    pub fn max_width(mut self, max_width: impl Into<gpui::Pixels>) -> Self {
        self.max_width = Some(max_width.into());
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            accessibility_label,
            trigger,
            content,
            placement,
            offset,
            gap,
            arrow,
            trigger_mode,
            click_after_release,
            hover_delays,
            toggle,
            open: controlled_open,
            on_open_change,
            safe_polygon,
            modal,
            inline,
            initial_focus,
            return_focus,
            default_open,
            disabled,
            focus_on_activation,
            tab_after_trigger,
            keep_mounted,
            width,
            max_width,
        } = self;

        let default_open = default_open && !disabled;
        let state: Entity<PopoverState> = window.use_keyed_state(
            ElementId::Name(format!("{id}-popover-state").into()),
            cx,
            |_, _| PopoverState {
                open: controlled_open.unwrap_or(default_open),
                origin: if controlled_open.is_none() && default_open {
                    OpenOrigin::Activation
                } else {
                    OpenOrigin::Programmatic
                },
                ..Default::default()
            },
        );
        let hover_enabled = trigger_mode == PopoverTrigger::All && !disabled;
        state.update(cx, |state, _| {
            state.sync(controlled_open, hover_enabled, on_open_change)
        });
        let open = state.read(cx).open && !disabled;
        let pinned = state.read(cx).origin == OpenOrigin::Activation && open;

        if hover_enabled && open && !pinned && !modal && state.read(cx).escape.is_none() {
            let weak = state.downgrade();
            let owner = window.window_handle();
            let escape = cx.intercept_keystrokes(move |event, window, cx| {
                if window.window_handle() != owner
                    || event.keystroke.key != "escape"
                    || event.keystroke.modifiers.modified()
                {
                    return;
                }
                if let Some(state) = weak.upgrade()
                    && state.read(cx).open
                    && state.read(cx).origin != OpenOrigin::Activation
                {
                    PopoverState::request(&state, false, OpenOrigin::Programmatic, window, cx);
                    cx.stop_propagation();
                }
            });
            state.update(cx, |state, _| state.escape = Some(escape));
        } else if (!open || pinned || modal) && state.read(cx).escape.is_some() {
            state.update(cx, |state, _| state.escape = None);
        }

        let mut trigger_container = div().flex().flex_shrink_0();
        if open && !modal && !focus_on_activation && initial_focus.is_none() {
            let dismiss_state = state.clone();
            trigger_container = trigger_container.on_key_down(move |event, window, cx| {
                if is_escape(event) {
                    PopoverState::request(
                        &dismiss_state,
                        false,
                        OpenOrigin::Programmatic,
                        window,
                        cx,
                    );
                    cx.stop_propagation();
                }
            });
        }
        if !disabled {
            let keyboard_state = state.clone();
            trigger_container = trigger_container.on_key_up(move |event, window, cx| {
                let stroke = &event.keystroke;
                if matches!(stroke.key.as_str(), "enter" | "space")
                    && !stroke.modifiers.modified()
                    && !window.default_prevented()
                {
                    PopoverState::activate(&keyboard_state, toggle, window, cx);
                    cx.stop_propagation();
                }
            });
            if !hover_enabled && !click_after_release {
                let mouse_state = state.clone();
                trigger_container =
                    trigger_container.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        PopoverState::activate(&mouse_state, toggle, window, cx);
                    });
            }
        }
        if let Some(trigger) = trigger {
            let trigger = match trigger {
                Anchor::Custom(element) => element,
                Anchor::Button(button) => button
                    .popup_trigger(gpui::accesskit::HasPopup::Dialog, open)
                    .into_any_element(),
            };
            trigger_container = trigger_container.child(trigger);
        }
        let trigger_container = if !disabled && !hover_enabled && click_after_release {
            let mouse_state = state.clone();
            trigger_container
                .id(ElementId::Name(format!("{id}-completed-click").into()))
                .on_click(move |event, window, cx| {
                    if event.mouse_position().is_some() && event.standard_click() {
                        PopoverState::activate(&mouse_state, toggle, window, cx);
                    }
                })
                .into_any_element()
        } else {
            trigger_container.into_any_element()
        };

        let dismiss_state = state.clone();
        let mut popup = Popup::new(id.to_string())
            .dialog(accessibility_label)
            .open(open)
            .placement_strategy(placement)
            .offset(offset)
            .gap(gap)
            .arrow(arrow)
            .trigger(trigger_container)
            .on_dismiss(move |window, cx| {
                PopoverState::request(&dismiss_state, false, OpenOrigin::Programmatic, window, cx);
            })
            .focus_on_open(pinned && focus_on_activation)
            .focus_return(return_focus)
            .tab_after_trigger(tab_after_trigger)
            .dismiss_on_focus_out(pinned)
            .keep_mounted(keep_mounted)
            .inline(inline)
            .modal(modal);
        if let Some(handle) = initial_focus {
            popup = popup.initial_focus(handle);
        }
        if hover_enabled {
            popup = popup.on_hover_change(safe_polygon, move |pointer, window, cx| {
                PopoverState::hover(&state, pointer, hover_delays, window, cx);
            });
        }
        if let Some(width) = width {
            popup = popup.width(width);
        }
        let available =
            (window.viewport_size().width - POPUP_OVERFLOW_PADDING * 2.).max(Pixels::ZERO);
        popup = popup.max_width(max_width.unwrap_or(available).min(available));
        if let Some(content) = content {
            popup = popup.content(move |window, cx| content(window, cx));
        }
        popup
    }
}

#[cfg(test)]
mod tests {
    use super::{OpenOrigin, PopoverState};
    use crate::theme::Theme;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn popover_keyboard_focus_returns_to_anchor(cx: &mut gpui::TestAppContext) {
        use gpui::{App, Context, FocusHandle, IntoElement, Render, Window, div, prelude::*, px};
        struct Page {
            anchor: FocusHandle,
            target: FocusHandle,
            modal: bool,
        }
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let target = self.target.clone();
                super::Popover::new("test-popover")
                    .accessibility_label("Actions")
                    .modal(self.modal)
                    .trigger_button(
                        crate::Button::new("trigger")
                            .label("Open")
                            .with_focus_handle(self.anchor.clone()),
                    )
                    .initial_focus(target.clone())
                    .content(move |_: &mut Window, _: &mut App| {
                        div().debug_selector(||"popover-content".into())
                            .p(px(10.))
                            .child("Choose an action to update the project settings for everyone in this workspace.")
                            .child(
                                crate::Button::new("action")
                                    .label("Edit")
                                    .with_focus_handle(target.clone()),
                            )
                            .into_any_element()
                    })
            }
        }
        cx.update(crate::init);
        for modal in [false, true] {
            let (page, cx) = cx.add_window_view(|_, cx| Page {
                anchor: cx.focus_handle(),
                target: cx.focus_handle(),
                modal,
            });
            cx.simulate_accessibility_activation();
            cx.simulate_resize(gpui::size(px(320.), px(240.)));
            cx.run_until_parked();
            cx.update(|window, cx| window.focus_next(cx));
            cx.simulate_keystrokes("enter");
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse("enter").unwrap(),
            });
            cx.run_until_parked();
            cx.update(|window, cx| {
                let tree = window.debug_a11y_tree_json().unwrap();
                assert!(tree.contains(r#""role": "Dialog""#));
                assert!(tree.contains(r#""label": "Actions""#));
                assert!(tree.contains(r#""expanded": true"#));
                assert!(page.read(cx).target.is_focused(window));
            });
            let bounds = cx.debug_bounds("popover-content").unwrap();
            assert!(
                bounds.left() >= px(0.)
                    && bounds.right() <= px(320.)
                    && bounds.bottom() <= px(240.),
                "{bounds:?}"
            );
            cx.simulate_keystrokes("escape");
            cx.run_until_parked();
            cx.update(|window, cx| {
                assert!(
                    !window
                        .debug_a11y_tree_json()
                        .unwrap()
                        .contains(r#""role": "Dialog""#)
                );
                assert!(
                    window
                        .debug_a11y_tree_json()
                        .unwrap()
                        .contains(r#""expanded": false"#)
                );
                assert!(page.read(cx).anchor.is_focused(window));
            });
        }
    }

    #[test]
    fn closing_a_keyboard_pinned_popover_allows_the_next_hover() {
        let mut state = PopoverState::default();
        state.set_open(true, OpenOrigin::Activation);
        state.hovered = true;
        state.set_open(false, OpenOrigin::Activation);
        assert!(!state.open);
        assert!(state.origin != OpenOrigin::Activation);
        assert!(state.dismissed);
    }

    #[test]
    fn theme_has_popup_shadow_for_the_panel() {
        let theme = Theme::light();
        assert!(!theme.shadows.popup.is_empty());
    }
}
