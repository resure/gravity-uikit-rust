//! Gravity [`Popup`] — the floating panel behind popups, menus, selects and popovers.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Popup/` (`Popup.tsx`, `Popup.scss`, `PopupArrow/`,
//! `constants.ts`): the floating container with
//!
//! * background `--g-color-base-float`, a 1px `--g-color-line-generic-solid` border (painted as
//!   a 1px ring shadow in Gravity), `border-radius: 4px` and the popup shadow
//!   (`0 8px 20px 1px var(--g-color-sfx-shadow)`);
//! * an optional arrow that points at the anchor;
//! * 12 floating-ui placements with viewport flipping and snapping, `4px` overflow padding and
//!   the `4px` default offset (plus the arrow's `8px` when the arrow is enabled);
//! * controlled [`Popup::open`] state; dismiss requests (Escape, click outside) are reported via
//!   [`Popup::on_dismiss`] so the owner stays the single source of truth.
//!
//! # Public API
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gpui::px;
//! # use gravity_uikit::{Button, Popup};
//! # use gravity_uikit::popup::PopupPlacement;
//! # fn build() -> impl gpui::IntoElement {
//! Popup::new("menu-popup")
//!     .open(true)
//!     .placement(PopupPlacement::BottomStart)
//!     .offset(gpui::point(px(0.0), px(4.0)))
//!     .arrow(true)
//!     .trigger(Button::new("open").label("Open"))
//!     .on_dismiss(|_window, _cx| { /* close the popup */ })
//!     .child("Popup content")
//! # }
//! ```
//!
//! [`Popup`] owns both the anchor (the trigger, laid out in normal flow) and the floating panel.
//! The panel is painted by a deferred window-level draw, so it escapes the clipping of scroll
//! containers, and it is positioned from the trigger's *current-frame* layout bounds (there is
//! no one-frame lag). Components that need to interpolate the trigger state can pass
//! [`Popup::trigger_fn`], which receives the resolved `open` flag.
//!
//! # Layer limitation (GPUI 0.2.2)
//!
//! GPUI cannot start a second deferred draw from inside a deferred draw. A [`Popup`] placed
//! inside another deferred overlay — e.g. a select inside a [`crate::Modal`] — would therefore
//! panic. Render popups above the app root instead of inside modal content, or use a
//! non-floating control there. Everything else (one popup inside a popover content, via the
//! owner's own tree, is also affected) shares this limitation.
//!
//! # Deviations from the web component
//!
//! * `Portal` and `container` are implicit: the panel always paints in a window-level layer.
//! * `disablePortal`, `strategy`, `floatingMiddlewares`, `focusOrder`, `initialFocus`,
//!   `role`/ARIA props and the enter/leave transitions have no GPUI equivalent and are omitted.
//! * `modal`, `keepMounted` and the focus guards are omitted; the panel takes focus on open
//!   (see [`Popup::focus_on_open`]) and restores the previous focus on close.
//! * Out-of-bounds repositioning is a simplified flip + snap with Gravity's 4px overflow
//!   padding instead of the full floating-ui middleware pipeline.

use std::{cell::RefCell, fmt, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Corner, DispatchPhase, Element, ElementId, FocusHandle,
    GlobalElementId, Hsla, IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent,
    ParentElement, PathBuilder, Pixels, Point, Size, Style, Styled, Window, canvas, div, point,
    prelude::*, px,
};

use crate::components::overlay::{is_escape, layer, viewport_bounds};
use crate::theme::ActiveTheme;

/// The default gap between the anchor and the popup (`FLOATING_OFFSET` in Gravity's
/// `Popup/constants.ts`).
pub const DEFAULT_POPUP_OFFSET: Pixels = px(4.0);
/// Extra main-axis gap reserved for the arrow (`ARROW_SIZE` in Gravity's `Popup/constants.ts`).
pub const POPUP_ARROW_OFFSET: Pixels = px(8.0);
/// Padding kept between the popup and the window edges (`OVERFLOW_PADDING`).
pub const POPUP_OVERFLOW_PADDING: Pixels = px(4.0);
/// The Gravity popup border radius (`--g-popup-border-radius: 4px`).
pub const POPUP_BORDER_RADIUS: Pixels = px(4.0);
/// Width of the rendered arrow (Gravity's arrow is an 18×9 rounded arch made of two 9×9
/// quarter-circle wrappers, see `Popup.scss` `$arrow-size: 18px` / `$arrow-offset: 9px`).
pub const POPUP_ARROW_WIDTH: f32 = 18.0;
/// Height of the rendered arrow (the visible protrusion of the Gravity arch).
pub const POPUP_ARROW_HEIGHT: f32 = 9.0;

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type ContentBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;
type TriggerBuilder = Rc<dyn Fn(bool, &mut Window, &mut App) -> AnyElement + 'static>;

/// A floating-ui-style placement of the popup relative to its anchor.
///
/// The names mirror Gravity's `PopupPlacement` (floating-ui): the first part selects the side
/// of the anchor the popup is placed on, the optional suffix selects the alignment along the
/// side (`start` aligned to the anchor start, `end` aligned to the anchor end, no suffix
/// centers the popup).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PopupPlacement {
    Top,
    TopStart,
    TopEnd,
    /// The floating-ui default: below the anchor, horizontally centered.
    #[default]
    Bottom,
    BottomStart,
    BottomEnd,
    Right,
    RightStart,
    RightEnd,
    Left,
    LeftStart,
    LeftEnd,
}

impl PopupPlacement {
    /// All placements, in the order Gravity's Storybook shows them.
    pub const ALL: [Self; 12] = [
        Self::TopStart,
        Self::Top,
        Self::TopEnd,
        Self::RightStart,
        Self::Right,
        Self::RightEnd,
        Self::BottomEnd,
        Self::Bottom,
        Self::BottomStart,
        Self::LeftEnd,
        Self::Left,
        Self::LeftStart,
    ];

    /// The Gravity/floating-ui CSS name, e.g. `"bottom-start"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::TopStart => "top-start",
            Self::TopEnd => "top-end",
            Self::Bottom => "bottom",
            Self::BottomStart => "bottom-start",
            Self::BottomEnd => "bottom-end",
            Self::Right => "right",
            Self::RightStart => "right-start",
            Self::RightEnd => "right-end",
            Self::Left => "left",
            Self::LeftStart => "left-start",
            Self::LeftEnd => "left-end",
        }
    }

    /// Maps the four-anchor-corner convenience [`Popup::anchor`] API to a placement.
    pub const fn from_anchor(corner: Corner) -> Self {
        match corner {
            Corner::TopLeft => Self::BottomStart,
            Corner::TopRight => Self::BottomEnd,
            Corner::BottomLeft => Self::TopStart,
            Corner::BottomRight => Self::TopEnd,
        }
    }

    fn side(self) -> PopupSide {
        match self {
            Self::Top | Self::TopStart | Self::TopEnd => PopupSide::Top,
            Self::Bottom | Self::BottomStart | Self::BottomEnd => PopupSide::Bottom,
            Self::Left | Self::LeftStart | Self::LeftEnd => PopupSide::Left,
            Self::Right | Self::RightStart | Self::RightEnd => PopupSide::Right,
        }
    }

    fn align(self) -> PopupAlign {
        match self {
            Self::Top | Self::Bottom | Self::Left | Self::Right => PopupAlign::Center,
            Self::TopStart | Self::BottomStart | Self::LeftStart | Self::RightStart => {
                PopupAlign::Start
            }
            Self::TopEnd | Self::BottomEnd | Self::LeftEnd | Self::RightEnd => PopupAlign::End,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PopupSide {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PopupAlign {
    Start,
    Center,
    End,
}

/// The direction the arrow points in (towards the anchor).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArrowDirection {
    Up,
    Down,
    Left,
    Right,
}

/// Per-element state that must survive across frames.
#[derive(Default)]
struct PopupRuntime {
    focus_handle: Option<FocusHandle>,
    was_open: bool,
    previous_focus: Option<FocusHandle>,
    anchor_bounds: Option<Bounds<Pixels>>,
    arrow_direction: Option<ArrowDirection>,
}

/// Internal layout state of [`Popup`] (public only because it is an associated type of
/// [`gpui::Element`]).
#[doc(hidden)]
pub struct PopupLayoutState {
    shared: Rc<RefCell<PopupRuntime>>,
    trigger: Option<AnyElement>,
    popup: Option<AnyElement>,
    popup_layout_id: Option<LayoutId>,
}

/// Internal prepaint state of [`Popup`].
#[doc(hidden)]
pub struct PopupPrepaintState {
    content_bounds: Option<Bounds<Pixels>>,
}

/// A Gravity floating popup: an anchored panel with optional arrow and dismissal handling.
///
/// See the [module docs](self) for the full API and the GPUI layer limitation.
pub struct Popup {
    id: String,
    open: bool,
    placement: PopupPlacement,
    offset: Point<Pixels>,
    arrow: bool,
    trigger: Option<AnyElement>,
    trigger_builder: Option<TriggerBuilder>,
    content: Vec<AnyElement>,
    content_builder: Option<ContentBuilder>,
    on_dismiss: Option<DismissHandler>,
    anchor_to: Option<Bounds<Pixels>>,
    focus_on_open: bool,
    dismiss_on_escape: bool,
    dismiss_on_click_outside: bool,
    width: Option<Pixels>,
    min_width: Option<Pixels>,
    max_width: Option<Pixels>,
}

impl fmt::Debug for Popup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Popup")
            .field("id", &self.id)
            .field("open", &self.open)
            .field("placement", &self.placement)
            .field("arrow", &self.arrow)
            .finish_non_exhaustive()
    }
}

impl Popup {
    /// A popup with the given `id` (also its element id — must be unique among siblings).
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            open: false,
            placement: PopupPlacement::default(),
            offset: Point::default(),
            arrow: false,
            trigger: None,
            trigger_builder: None,
            content: Vec::new(),
            content_builder: None,
            on_dismiss: None,
            anchor_to: None,
            focus_on_open: true,
            dismiss_on_escape: true,
            dismiss_on_click_outside: true,
            width: None,
            min_width: None,
            max_width: None,
        }
    }

    /// Controlled visibility (Gravity `open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The element the popup is anchored to, rendered in normal flow.
    ///
    /// If no trigger is given the popup anchors to the (usually zero-sized) box the `Popup`
    /// element occupies in the layout, or to [`Popup::anchor_to`] bounds when provided.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Like [`Popup::trigger`], but the builder also receives the resolved `open` flag so the
    /// trigger can reflect the popup state (e.g. a selected button).
    pub fn trigger_fn(
        mut self,
        builder: impl Fn(bool, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.trigger_builder = Some(Rc::new(builder));
        self
    }

    /// A floating-ui placement (default: [`PopupPlacement::Bottom`]).
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// The four-corner shortcut: `TopLeft` places the popup below-left of the anchor,
    /// `BottomLeft` above-left, and the right variants mirror that horizontally.
    pub fn anchor(mut self, corner: Corner) -> Self {
        self.placement = PopupPlacement::from_anchor(corner);
        self
    }

    /// An additional screen-space offset applied after the placement is resolved
    /// (the default Gravity gap of 4px is added automatically, exactly like the web component).
    pub fn offset(mut self, offset: Point<Pixels>) -> Self {
        self.offset = offset;
        self
    }

    /// Render an arrow pointing at the anchor (Gravity `hasArrow`).
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    /// Called when the popup wants to close: Escape or a click outside the panel and trigger.
    /// The popup does not close itself — update [`Popup::open`] and re-render.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// Anchors the popup to explicit window bounds instead of a trigger element.
    ///
    /// Useful for context menus and for owners that already know the anchor bounds; when set,
    /// it takes precedence over the trigger bounds.
    pub fn anchor_to(mut self, bounds: Bounds<Pixels>) -> Self {
        self.anchor_to = Some(bounds);
        self
    }

    /// Whether the panel takes keyboard focus when it opens (default `true`).
    ///
    /// Taking focus makes Escape and keyboard navigation inside the panel work.
    pub fn focus_on_open(mut self, focus_on_open: bool) -> Self {
        self.focus_on_open = focus_on_open;
        self
    }

    /// Whether Escape requests dismissal (default `true`).
    pub fn dismiss_on_escape(mut self, dismiss_on_escape: bool) -> Self {
        self.dismiss_on_escape = dismiss_on_escape;
        self
    }

    /// Whether a click outside the panel and trigger requests dismissal (default `true`).
    pub fn dismiss_on_click_outside(mut self, dismiss_on_click_outside: bool) -> Self {
        self.dismiss_on_click_outside = dismiss_on_click_outside;
        self
    }

    /// A fixed panel width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// A minimum panel width.
    pub fn min_width(mut self, min_width: impl Into<Pixels>) -> Self {
        self.min_width = Some(min_width.into());
        self
    }

    /// A maximum panel width.
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = Some(max_width.into());
        self
    }

    /// Adds the panel content lazily, from a builder that has access to `window`/`cx`.
    pub fn content(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content_builder = Some(Rc::new(builder));
        self
    }

    fn build_panel(
        &mut self,
        window: &mut Window,
        cx: &mut App,
        shared: &Rc<RefCell<PopupRuntime>>,
    ) -> AnyElement {
        let theme = cx.theme();
        let focus_handle = shared.borrow().focus_handle.clone();
        let arrow_shared = shared.clone();
        let arrow_enabled = self.arrow;

        let mut panel = div()
            .id(ElementId::Name(format!("{}-panel", self.id).into()))
            .relative()
            .flex()
            .flex_col()
            .bg(theme.color.base_float)
            .rounded(POPUP_BORDER_RADIUS)
            .shadow(theme.shadows.popup.clone())
            .occlude()
            .when_some(focus_handle, |this, handle| this.track_focus(&handle))
            .when_some(self.width, |this, width| this.w(width))
            .when_some(self.min_width, |this, width| this.min_w(width))
            .when_some(self.max_width, |this, width| this.max_w(width));

        for child in self.content.drain(..) {
            panel = panel.child(child);
        }
        if let Some(builder) = self.content_builder.clone() {
            panel = panel.child(builder(window, cx));
        }
        if arrow_enabled {
            panel = panel.child(
                canvas(
                    |_bounds, _window, _cx| {},
                    move |bounds, _, window, cx| {
                        paint_arrow(bounds, &arrow_shared, window, cx);
                    },
                )
                .absolute()
                .inset_0(),
            );
        }

        panel.into_any_element()
    }
}

impl ParentElement for Popup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl IntoElement for Popup {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Popup {
    type RequestLayoutState = PopupLayoutState;
    type PrepaintState = PopupPrepaintState;

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(self.id.clone().into()))
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let shared =
            window.with_optional_element_state::<Rc<RefCell<PopupRuntime>>, _>(id, |state, _| {
                let shared = match state {
                    Some(Some(shared)) => shared,
                    _ => Rc::new(RefCell::new(PopupRuntime::default())),
                };
                (shared.clone(), Some(shared))
            });

        if shared.borrow().focus_handle.is_none() {
            shared.borrow_mut().focus_handle = Some(cx.focus_handle());
        }

        let trigger = if let Some(builder) = self.trigger_builder.clone() {
            Some(builder(self.open, window, cx))
        } else {
            self.trigger.take()
        };
        let mut trigger = trigger;
        let trigger_layout_id = trigger
            .as_mut()
            .map(|trigger| trigger.request_layout(window, cx));

        let popup = if self.open {
            let panel = self.build_panel(window, cx, &shared);
            Some(panel)
        } else {
            None
        };
        let mut popup = popup;
        let popup_layout_id = popup.as_mut().map(|popup| popup.request_layout(window, cx));

        let layout_id = window.request_layout(Style::default(), trigger_layout_id, cx);

        (
            layout_id,
            PopupLayoutState {
                shared,
                trigger,
                popup,
                popup_layout_id,
            },
        )
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        if let Some(trigger) = request_layout.trigger.as_mut() {
            trigger.prepaint(window, cx);
        }

        let anchor_bounds = self.anchor_to.unwrap_or(bounds);
        let mut content_bounds = None;
        let mut arrow_direction = None;

        if self.open {
            if let Some(popup_layout_id) = request_layout.popup_layout_id {
                let viewport = viewport_bounds(window);
                window.compute_layout(popup_layout_id, viewport.size.into(), cx);
                let popup_bounds = window.layout_bounds(popup_layout_id);
                let (origin, side) = resolve_position(
                    self.placement,
                    anchor_bounds,
                    popup_bounds.size,
                    self.offset,
                    viewport,
                    self.arrow,
                );
                let content = Bounds {
                    origin,
                    size: popup_bounds.size,
                };
                content_bounds = Some(content);
                arrow_direction = Some(side.arrow_direction());

                let offset = origin - popup_bounds.origin;
                if let Some(popup) = request_layout.popup.take() {
                    window.defer_draw(popup, offset, layer::POPUP);
                }
            }
        }

        let mut focus_to_restore = None;
        {
            let mut runtime = request_layout.shared.borrow_mut();
            runtime.anchor_bounds = Some(anchor_bounds);
            runtime.arrow_direction = arrow_direction;

            if self.open && !runtime.was_open {
                runtime.previous_focus = window.focused(cx);
                runtime.was_open = true;
            } else if !self.open && runtime.was_open {
                runtime.was_open = false;
                focus_to_restore = runtime.previous_focus.take();
            }
        }
        if self.open && self.focus_on_open {
            let handle = request_layout.shared.borrow().focus_handle.clone();
            if let Some(handle) = handle {
                window.focus(&handle);
            }
        } else if let Some(previous) = focus_to_restore {
            if !previous.is_focused(window) {
                window.focus(&previous);
            }
        }

        PopupPrepaintState { content_bounds }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(trigger) = request_layout.trigger.as_mut() {
            trigger.paint(window, cx);
        }

        if !self.open {
            return;
        }
        let Some(content_bounds) = prepaint.content_bounds else {
            return;
        };
        let anchor_bounds = request_layout.shared.borrow().anchor_bounds;

        if self.dismiss_on_click_outside {
            if let Some(handler) = self.on_dismiss.clone() {
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                        return;
                    }
                    if content_bounds.contains(&event.position) {
                        return;
                    }
                    if anchor_bounds.is_some_and(|bounds| bounds.contains(&event.position)) {
                        return;
                    }
                    handler(window, cx);
                });
            }
        }

        if self.dismiss_on_escape {
            if let Some(handler) = self.on_dismiss.clone() {
                window.on_key_event(move |event: &KeyDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble && is_escape(event) {
                        handler(window, cx);
                    }
                });
            }
        }
    }
}

impl PopupSide {
    fn arrow_direction(self) -> ArrowDirection {
        match self {
            Self::Top => ArrowDirection::Down,
            Self::Bottom => ArrowDirection::Up,
            Self::Left => ArrowDirection::Right,
            Self::Right => ArrowDirection::Left,
        }
    }
}

/// Resolves the final popup origin for a placement, flipping and snapping against the window
/// like floating-ui's `flip` + `shift` middleware with Gravity's 4px overflow padding.
fn resolve_position(
    placement: PopupPlacement,
    anchor: Bounds<Pixels>,
    popup_size: Size<Pixels>,
    offset: Point<Pixels>,
    viewport: Bounds<Pixels>,
    has_arrow: bool,
) -> (Point<Pixels>, PopupSide) {
    let main = DEFAULT_POPUP_OFFSET
        + if has_arrow {
            POPUP_ARROW_OFFSET
        } else {
            px(0.0)
        };
    let padding = POPUP_OVERFLOW_PADDING;
    let min_left = viewport.left() + padding;
    let min_top = viewport.top() + padding;
    let max_right = viewport.right() - padding;
    let max_bottom = viewport.bottom() - padding;

    let width = popup_size.width;
    let height = popup_size.height;
    let align = placement.align();

    let cross_start =
        |align: PopupAlign, anchor_start: Pixels, anchor_end: Pixels, size: Pixels| match align {
            PopupAlign::Start => anchor_start,
            PopupAlign::Center => anchor_start + (anchor_end - anchor_start) * 0.5 - size * 0.5,
            PopupAlign::End => anchor_end - size,
        };

    let mut side = placement.side();
    match side {
        PopupSide::Bottom => {
            if anchor.bottom() + main + height > max_bottom
                && anchor.top() - main - height >= min_top
            {
                side = PopupSide::Top;
            }
        }
        PopupSide::Top => {
            if anchor.top() - main - height < min_top
                && anchor.bottom() + main + height <= max_bottom
            {
                side = PopupSide::Bottom;
            }
        }
        PopupSide::Right => {
            if anchor.right() + main + width > max_right && anchor.left() - main - width >= min_left
            {
                side = PopupSide::Left;
            }
        }
        PopupSide::Left => {
            if anchor.left() - main - width < min_left && anchor.right() + main + width <= max_right
            {
                side = PopupSide::Right;
            }
        }
    }

    let mut origin = match side {
        PopupSide::Bottom => point(
            cross_start(align, anchor.left(), anchor.right(), width),
            anchor.bottom() + main,
        ),
        PopupSide::Top => point(
            cross_start(align, anchor.left(), anchor.right(), width),
            anchor.top() - main - height,
        ),
        PopupSide::Right => point(
            anchor.right() + main,
            cross_start(align, anchor.top(), anchor.bottom(), height),
        ),
        PopupSide::Left => point(
            anchor.left() - main - width,
            cross_start(align, anchor.top(), anchor.bottom(), height),
        ),
    };

    // Snap the cross axis into the window, then make sure the popup stays inside the window on
    // the main axis too (which can happen when the popup is larger than the window).
    match side {
        PopupSide::Top | PopupSide::Bottom => {
            origin.x = clamp(origin.x, min_left, max_right - width);
            origin.y = clamp(origin.y, min_top, max_bottom - height);
        }
        PopupSide::Left | PopupSide::Right => {
            origin.y = clamp(origin.y, min_top, max_bottom - height);
            origin.x = clamp(origin.x, min_left, max_right - width);
        }
    }
    (point(origin.x + offset.x, origin.y + offset.y), side)
}

fn clamp(value: Pixels, min: Pixels, max: Pixels) -> Pixels {
    if max < min {
        min
    } else {
        value.max(min).min(max)
    }
}

/// Paints the Gravity popup arrow: an 18×9 rounded arch with a 1px border in the popup
/// border colour and the popup background as its fill, pointing at the anchor.
///
/// Gravity implements the arrow as two 9×9 `overflow: hidden` wrappers, each clipping a large
/// bordered circle, which yields a soft dome rather than a triangle (see `Popup.scss`
/// `$arrow-size`, `$arrow-offset`, `$arrow-border`). The port draws the same silhouette with two
/// quadratic curves and an outer + inner fill to get the crisp 1px border.
fn paint_arrow(
    bounds: Bounds<Pixels>,
    shared: &Rc<RefCell<PopupRuntime>>,
    window: &mut Window,
    cx: &mut App,
) {
    let (anchor, direction) = {
        let runtime = shared.borrow();
        (runtime.anchor_bounds, runtime.arrow_direction)
    };
    let (Some(anchor), Some(direction)) = (anchor, direction) else {
        return;
    };

    let theme = cx.theme();
    let border: Hsla = theme.color.line_generic_solid.into();
    let fill: Hsla = theme.color.base_float.into();

    // The outer silhouette is 1px larger in every direction, which leaves a 1px border once the
    // inner silhouette is painted over it in the background colour.
    paint_arch(
        window,
        arch_geometry(bounds, anchor, direction, 1.0),
        border,
    );
    paint_arch(window, arch_geometry(bounds, anchor, direction, 0.0), fill);
}

/// The two quadratic curves of the arrow arch, in window coordinates.
struct ArchGeometry {
    base_start: Point<Pixels>,
    tip: Point<Pixels>,
    base_end: Point<Pixels>,
    control_start: Point<Pixels>,
    control_end: Point<Pixels>,
}

fn paint_arch(window: &mut Window, geometry: ArchGeometry, color: Hsla) {
    let mut builder = PathBuilder::fill();
    builder.move_to(geometry.base_start);
    builder.curve_to(geometry.tip, geometry.control_start);
    builder.curve_to(geometry.base_end, geometry.control_end);
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Computes the arrow arch: the base lies on the popup edge that faces the anchor, the tip points
/// at the anchor. `grow` expands the arch outwards (0 = the visible inner silhouette, 1 = the
/// border silhouette).
fn arch_geometry(
    content: Bounds<Pixels>,
    anchor: Bounds<Pixels>,
    direction: ArrowDirection,
    grow: f32,
) -> ArchGeometry {
    let half = px(POPUP_ARROW_WIDTH * 0.5 + grow);
    let depth = px(POPUP_ARROW_HEIGHT + grow);
    // Keep the arrow inside the straight part of the panel edge (away from the 4px corners).
    let margin = px(POPUP_ARROW_WIDTH * 0.5 + 4.0);
    let center_x = clamp(
        anchor.left() + anchor.size.width * 0.5,
        content.left() + margin,
        content.right() - margin,
    );
    let center_y = clamp(
        anchor.top() + anchor.size.height * 0.5,
        content.top() + margin,
        content.bottom() - margin,
    );
    match direction {
        ArrowDirection::Up => ArchGeometry {
            base_start: point(center_x - half, content.top()),
            tip: point(center_x, content.top() - depth),
            base_end: point(center_x + half, content.top()),
            control_start: point(center_x - half, content.top() - depth),
            control_end: point(center_x + half, content.top() - depth),
        },
        ArrowDirection::Down => ArchGeometry {
            base_start: point(center_x - half, content.bottom()),
            tip: point(center_x, content.bottom() + depth),
            base_end: point(center_x + half, content.bottom()),
            control_start: point(center_x - half, content.bottom() + depth),
            control_end: point(center_x + half, content.bottom() + depth),
        },
        ArrowDirection::Left => ArchGeometry {
            base_start: point(content.left(), center_y - half),
            tip: point(content.left() - depth, center_y),
            base_end: point(content.left(), center_y + half),
            control_start: point(content.left() - depth, center_y - half),
            control_end: point(content.left() - depth, center_y + half),
        },
        ArrowDirection::Right => ArchGeometry {
            base_start: point(content.right(), center_y - half),
            tip: point(content.right() + depth, center_y),
            base_end: point(content.right(), center_y + half),
            control_start: point(content.right() + depth, center_y - half),
            control_end: point(content.right() + depth, center_y + half),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Bounds, size};

    fn bounds(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(w), px(h)),
        }
    }

    #[test]
    fn placement_names_match_floating_ui() {
        for placement in PopupPlacement::ALL {
            assert!(!placement.name().is_empty());
        }
        assert_eq!(PopupPlacement::BottomStart.name(), "bottom-start");
        assert_eq!(
            PopupPlacement::from_anchor(Corner::TopLeft),
            PopupPlacement::BottomStart
        );
        assert_eq!(
            PopupPlacement::from_anchor(Corner::BottomRight),
            PopupPlacement::TopEnd
        );
    }

    #[test]
    fn bottom_start_is_positioned_below_and_start_aligned() {
        let anchor = bounds(100.0, 100.0, 80.0, 28.0);
        let viewport = bounds(0.0, 0.0, 800.0, 600.0);
        let (origin, side) = resolve_position(
            PopupPlacement::BottomStart,
            anchor,
            size(px(120.0), px(90.0)),
            Point::default(),
            viewport,
            false,
        );
        assert_eq!(side, PopupSide::Bottom);
        assert_eq!(origin, point(px(100.0), px(132.0)));
    }

    #[test]
    fn overflowing_bottom_popup_flips_to_top() {
        let anchor = bounds(100.0, 520.0, 80.0, 28.0);
        let viewport = bounds(0.0, 0.0, 800.0, 600.0);
        let (origin, side) = resolve_position(
            PopupPlacement::BottomStart,
            anchor,
            size(px(120.0), px(90.0)),
            Point::default(),
            viewport,
            false,
        );
        assert_eq!(side, PopupSide::Top);
        assert_eq!(origin, point(px(100.0), px(426.0)));
    }

    #[test]
    fn popup_is_snapped_into_the_viewport() {
        let anchor = bounds(760.0, 100.0, 30.0, 28.0);
        let viewport = bounds(0.0, 0.0, 800.0, 600.0);
        let (origin, _) = resolve_position(
            PopupPlacement::BottomEnd,
            anchor,
            size(px(200.0), px(100.0)),
            Point::default(),
            viewport,
            false,
        );
        // `bottom-end` right-aligns the popup with the anchor's right edge: 760 + 30 = 790,
        // which is still inside the viewport minus the 4px overflow padding (796), so
        // floating-ui's shift middleware leaves the popup untouched at 790 - 200 = 590.
        assert_eq!(origin.x, px(590.0));

        // An anchor partly outside the viewport forces the shift: the popup is snapped to the
        // 4px padding, i.e. its right edge sits at 800 - 4.
        let anchor = bounds(790.0, 100.0, 30.0, 28.0);
        let (origin, _) = resolve_position(
            PopupPlacement::BottomEnd,
            anchor,
            size(px(200.0), px(100.0)),
            Point::default(),
            viewport,
            false,
        );
        assert_eq!(origin.x, px(800.0 - 4.0 - 200.0));
    }

    #[test]
    fn arrow_points_towards_the_anchor() {
        let content = bounds(100.0, 100.0, 200.0, 100.0);
        let anchor = bounds(150.0, 40.0, 100.0, 28.0);
        // The popup sits below the anchor; the arrow base lies on the popup top edge and the tip
        // protrudes above it by `POPUP_ARROW_HEIGHT`.
        let arrow = arch_geometry(content, anchor, ArrowDirection::Up, 0.0);
        assert_eq!(arrow.base_start.y, px(100.0));
        assert_eq!(arrow.base_end.y, px(100.0));
        assert_eq!(arrow.tip.y, px(100.0 - POPUP_ARROW_HEIGHT));
        assert_eq!(arrow.control_start.y, px(100.0 - POPUP_ARROW_HEIGHT));
        assert_eq!(arrow.control_end.y, px(100.0 - POPUP_ARROW_HEIGHT));
    }

    #[test]
    fn arrow_arch_is_expanded_for_the_border() {
        let content = bounds(100.0, 100.0, 200.0, 100.0);
        let anchor = bounds(150.0, 40.0, 100.0, 28.0);
        let inner = arch_geometry(content, anchor, ArrowDirection::Up, 0.0);
        let outer = arch_geometry(content, anchor, ArrowDirection::Up, 1.0);
        assert_eq!(outer.tip.y, inner.tip.y - px(1.0));
        assert_eq!(outer.base_start.x, inner.base_start.x - px(1.0));
        assert_eq!(outer.base_end.x, inner.base_end.x + px(1.0));
    }
}
