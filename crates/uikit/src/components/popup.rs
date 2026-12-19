//! Gravity [`Popup`] — the floating panel behind popups, menus, selects and popovers.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Popup/` (`Popup.tsx`, `Popup.scss`, `PopupArrow/`,
//! `constants.ts`): the floating container with
//!
//! * default background `--g-color-base-float`, a 1px `--g-color-line-generic-solid` border (painted as
//!   a 1px ring shadow in Gravity), `border-radius: 4px` and the popup shadow
//!   (`0 8px 20px 1px var(--g-color-sfx-shadow)`);
//! * an optional arrow that points at the anchor and start/end alignment inherited from ThemeProvider;
//! * 12 floating-ui placements, ordered fallbacks, automatic placement, `4px` overflow padding and
//!   the `4px` default offset (plus the arrow's `8px` when the arrow is enabled);
//! * controlled [`Popup::open`] state; dismiss requests (Escape, click outside) are reported via
//!   [`Popup::on_dismiss`] so the owner stays the single source of truth;
//! * 100 ms enter and leave transitions using opacity and the resolved placement.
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
//! no one-frame lag). Use [`Popup::inline`] to position and clip inside the anchor's ancestors.
//! Components that need to interpolate the trigger state can pass
//! [`Popup::trigger_fn`], which receives the resolved `open` flag.
//!
//! Popups can open inside other Gravity UI overlays, including Modal and Drawer. A custom
//! overlay built with GPUI's raw `deferred` still cannot host a popup.
//!
//! # Deviations from the web component
//!
//! * Panels use the window as the portal container.
//! * `strategy`, `floatingMiddlewares`, `focusOrder`,
//!   and `role`/ARIA props are omitted.
//! * Use [`Popup::modal`] to cycle Tab focus inside the panel.
//! * Keep supplying panel children during close to show the exit transition.
//! * By default placement checks the preferred, opposite and perpendicular sides, and dismissal
//!   responds to Escape and outside presses. Opt into ordered placements and focus-out dismissal.

use std::{
    cell::{Cell, RefCell},
    fmt,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AlignItems, Anchor, AnyElement, App, Bounds, DispatchPhase, Display, Element, ElementId,
    FocusHandle, GlobalElementId, Hitbox, HitboxBehavior, Hsla, IntoElement, KeyDownEvent,
    LayoutId, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, ParentElement,
    PathBuilder, Pixels, Point, Size, Style, Styled, Window, canvas, div, point, prelude::*, px,
    relative,
};

use crate::components::overlay::{
    AnchoredTabOrder, FloatingMotion, FocusGuards, InlineLayer, LayerArea, LayerFocus,
    OverlayEasing, OverlayFocusReturn, OverlayTransition, TransitionHandler, defer_focused_layer,
    is_escape, layer, on_anchored_tab, prefers_reduced_motion, viewport_bounds,
    with_hidden_overlay,
};
use crate::theme::{ActiveTheme, DEFAULT_POPUP_BORDER_RADIUS, Direction, direction, spacing};

#[path = "popup_hover.rs"]
mod hover;

use hover::{HoverGeometry, HoverPath, HoverRegion, TRAVEL_TIMEOUT};

/// The default gap between the anchor and the popup (`FLOATING_OFFSET` in Gravity's
/// `Popup/constants.ts`).
pub const DEFAULT_POPUP_OFFSET: Pixels = px(4.0);
/// Extra main-axis gap reserved for the arrow (`ARROW_SIZE` in Gravity's `Popup/constants.ts`).
pub const POPUP_ARROW_OFFSET: Pixels = px(8.0);
/// Padding kept between the popup and the window edges (`OVERFLOW_PADDING`).
pub const POPUP_OVERFLOW_PADDING: Pixels = px(4.0);
/// The Gravity popup border radius (`--g-popup-border-radius: 4px`).
pub const POPUP_BORDER_RADIUS: Pixels = DEFAULT_POPUP_BORDER_RADIUS;
/// Width of the rendered arrow (Gravity's arrow is an 18×9 rounded arch made of two 9×9
/// quarter-circle wrappers, see `Popup.scss` `$arrow-size: 18px` / `$arrow-offset: 9px`).
pub const POPUP_ARROW_WIDTH: f32 = 18.0;
/// Height of the rendered arrow (the visible protrusion of the Gravity arch).
pub const POPUP_ARROW_HEIGHT: f32 = 9.0;

pub(crate) const TRANSITION_DURATION: Duration = Duration::from_millis(100);
const TRANSITION_DISTANCE: Pixels = px(10.0);

#[derive(Default)]
pub(crate) struct PopupHover {
    pub hovered: bool,
    pub anchor_position: Option<Point<Pixels>>,
}

type HoverHandler = Rc<dyn Fn(PopupHover, &mut Window, &mut App)>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PopupDismissReason {
    Escape,
    OutsidePress,
    FocusOut,
}

type DismissHandler = Rc<dyn Fn(PopupDismissReason, &mut Window, &mut App) + 'static>;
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

    pub const fn from_anchor(anchor: Anchor) -> Self {
        match anchor {
            Anchor::TopCenter => Self::Bottom,
            Anchor::BottomCenter => Self::Top,
            Anchor::LeftCenter => Self::Right,
            Anchor::RightCenter => Self::Left,
            Anchor::TopLeft => Self::BottomStart,
            Anchor::TopRight => Self::BottomEnd,
            Anchor::BottomLeft => Self::TopStart,
            Anchor::BottomRight => Self::TopEnd,
        }
    }

    fn for_side(side: PopupSide, align: PopupAlign) -> Self {
        match (side, align) {
            (PopupSide::Top, PopupAlign::Start) => Self::TopStart,
            (PopupSide::Top, PopupAlign::Center) => Self::Top,
            (PopupSide::Top, PopupAlign::End) => Self::TopEnd,
            (PopupSide::Bottom, PopupAlign::Start) => Self::BottomStart,
            (PopupSide::Bottom, PopupAlign::Center) => Self::Bottom,
            (PopupSide::Bottom, PopupAlign::End) => Self::BottomEnd,
            (PopupSide::Left, PopupAlign::Start) => Self::LeftStart,
            (PopupSide::Left, PopupAlign::Center) => Self::Left,
            (PopupSide::Left, PopupAlign::End) => Self::LeftEnd,
            (PopupSide::Right, PopupAlign::Start) => Self::RightStart,
            (PopupSide::Right, PopupAlign::Center) => Self::Right,
            (PopupSide::Right, PopupAlign::End) => Self::RightEnd,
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

    fn physical(self, direction: Direction) -> Self {
        if direction.is_rtl() {
            match self {
                Self::TopStart => Self::TopEnd,
                Self::TopEnd => Self::TopStart,
                Self::BottomStart => Self::BottomEnd,
                Self::BottomEnd => Self::BottomStart,
                _ => self,
            }
        } else {
            self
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

/// Alignment to prefer when a popup chooses the side with the most space.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PopupAutoAlignment {
    /// Maps to Gravity's `auto` placement.
    #[default]
    Center,
    /// Maps to Gravity's `auto-start` placement.
    Start,
    /// Maps to Gravity's `auto-end` placement.
    End,
}

#[derive(Debug)]
pub(crate) enum PlacementStrategy {
    Preferred(PopupPlacement),
    Physical(PopupPlacement),
    Ordered(Vec<PopupPlacement>),
    Automatic(PopupAutoAlignment),
}

impl PlacementStrategy {
    pub(super) fn ordered(
        placements: impl IntoIterator<Item = PopupPlacement>,
        default: PopupPlacement,
    ) -> Self {
        let placements: Vec<_> = placements.into_iter().collect();
        if placements.is_empty() {
            Self::Preferred(default)
        } else {
            Self::Ordered(placements)
        }
    }
}

enum PopupAnchor {
    Fixed(Bounds<Pixels>),
    Measured(Rc<Cell<Option<Bounds<Pixels>>>>),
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
    trigger_focus: Option<FocusHandle>,
    tab_order: Option<Rc<AnchoredTabOrder>>,
    focus_inside: bool,
    guards: Option<Rc<FocusGuards>>,
    hover: HoverPath,
    was_open: bool,
    previous_focus: Option<FocusHandle>,
    area: Option<LayerArea>,
    anchor_bounds: Option<Bounds<Pixels>>,
    arrow_direction: Option<ArrowDirection>,
    motion: FloatingMotion,
}

/// Internal layout state of [`Popup`] (public only because it is an associated type of
/// [`gpui::Element`]).
#[doc(hidden)]
pub struct PopupLayoutState {
    shared: Rc<RefCell<PopupRuntime>>,
    trigger: Option<AnyElement>,
    trigger_layout_id: Option<LayoutId>,
    tab_order: Option<Rc<AnchoredTabOrder>>,
    popup: Option<AnyElement>,
    popup_layout_id: Option<LayoutId>,
    progress: f32,
}

/// Internal prepaint state of [`Popup`].
#[doc(hidden)]
pub struct PopupPrepaintState {
    area: Option<LayerArea>,
    inline_layer: Option<InlineLayer>,
    hover_anchor: Option<Hitbox>,
    hover_geometry: Option<HoverGeometry>,
}

#[derive(Clone, Copy)]
struct ViewportShift {
    padding: Pixels,
    cross_offset: Pixels,
}

/// A Gravity floating popup: an anchored panel with optional arrow and dismissal handling.
///
/// See the [module docs](self) for the full API and the GPUI layer limitation.
pub struct Popup {
    id: String,
    open: bool,
    placement: PlacementStrategy,
    offset: Point<Pixels>,
    gap: Pixels,
    arrow: bool,
    trigger: Option<AnyElement>,
    trigger_builder: Option<TriggerBuilder>,
    stretch_trigger: bool,
    content: Vec<AnyElement>,
    content_builder: Option<ContentBuilder>,
    on_dismiss: Option<DismissHandler>,
    on_hover_change: Option<HoverHandler>,
    safe_polygon: bool,
    anchor_to: Option<PopupAnchor>,
    focus_on_open: bool,
    tab_after_trigger: bool,
    modal: bool,
    dialog: bool,
    dialog_label: Option<gpui::SharedString>,
    inline: bool,
    initial_focus: Option<FocusHandle>,
    return_focus: OverlayFocusReturn,
    dismiss_on_escape: bool,
    dismiss_on_click_outside: bool,
    dismiss_on_focus_out: bool,
    contains_owned_panel: Option<Rc<dyn Fn(Point<Pixels>) -> bool>>,
    keep_mounted: bool,
    disable_transition: bool,
    on_transition: Option<TransitionHandler>,
    width: Option<Pixels>,
    min_width: Option<Pixels>,
    max_width: Option<Pixels>,
    max_height: Option<Pixels>,
    viewport_shift: Option<ViewportShift>,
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
            placement: PlacementStrategy::Preferred(PopupPlacement::default()),
            offset: Point::default(),
            gap: DEFAULT_POPUP_OFFSET,
            arrow: false,
            trigger: None,
            trigger_builder: None,
            stretch_trigger: false,
            content: Vec::new(),
            content_builder: None,
            on_dismiss: None,
            on_hover_change: None,
            safe_polygon: false,
            anchor_to: None,
            focus_on_open: true,
            tab_after_trigger: false,
            modal: false,
            dialog: false,
            dialog_label: None,
            inline: false,
            initial_focus: None,
            return_focus: OverlayFocusReturn::Previous,
            dismiss_on_escape: true,
            dismiss_on_click_outside: true,
            dismiss_on_focus_out: false,
            contains_owned_panel: None,
            keep_mounted: false,
            disable_transition: false,
            on_transition: None,
            width: None,
            min_width: None,
            max_width: None,
            max_height: None,
            viewport_shift: None,
        }
    }

    pub(crate) fn on_hover_change(
        mut self,
        safe_polygon: bool,
        handler: impl Fn(PopupHover, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.safe_polygon = safe_polygon;
        self.on_hover_change = Some(Rc::new(handler));
        self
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

    pub(super) fn stretch_trigger(mut self) -> Self {
        self.stretch_trigger = true;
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
        self.placement = PlacementStrategy::Preferred(placement);
        self
    }

    /// Sets the preferred placement followed by each fallback, in order.
    ///
    /// An empty sequence restores the default placement.
    pub fn placements(mut self, placements: impl IntoIterator<Item = PopupPlacement>) -> Self {
        self.placement = PlacementStrategy::ordered(placements, PopupPlacement::default());
        self
    }

    /// Chooses the side with the most room, with the given cross-axis alignment preference.
    pub fn auto_placement(mut self, alignment: PopupAutoAlignment) -> Self {
        self.placement = PlacementStrategy::Automatic(alignment);
        self
    }

    pub(super) fn placement_strategy(mut self, strategy: PlacementStrategy) -> Self {
        self.placement = strategy;
        self
    }

    /// `TopLeft` places the popup below-left of the anchor,
    /// `BottomLeft` above-left, and the right variants mirror that horizontally.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.placement = PlacementStrategy::Physical(PopupPlacement::from_anchor(anchor));
        self
    }

    /// Adds a screen-space offset to every candidate placement.
    pub fn offset(mut self, offset: Point<Pixels>) -> Self {
        self.offset = offset;
        self
    }

    /// Sets the anchor-to-panel gap along the resolved side (default 4 px, plus arrow clearance).
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = gap;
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
        self.on_dismiss = Some(Rc::new(move |_, window, cx| handler(window, cx)));
        self
    }

    pub(super) fn on_dismiss_reason(
        mut self,
        handler: impl Fn(PopupDismissReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// Anchors the popup to explicit window bounds instead of a trigger element.
    ///
    /// Useful for context menus and for owners that already know the anchor bounds; when set,
    /// it takes precedence over the trigger bounds.
    pub fn anchor_to(mut self, bounds: Bounds<Pixels>) -> Self {
        self.anchor_to = Some(PopupAnchor::Fixed(bounds));
        self
    }

    pub(super) fn anchor_to_measured(mut self, bounds: Rc<Cell<Option<Bounds<Pixels>>>>) -> Self {
        self.anchor_to = Some(PopupAnchor::Measured(bounds));
        self
    }

    /// Whether the panel takes keyboard focus when it opens (default `true`).
    ///
    /// Taking focus makes Escape and keyboard navigation inside the panel work.
    pub fn focus_on_open(mut self, focus_on_open: bool) -> Self {
        self.focus_on_open = focus_on_open;
        self
    }

    pub(crate) fn tab_after_trigger(mut self, enabled: bool) -> Self {
        self.tab_after_trigger = enabled;
        self
    }

    pub(super) fn dialog(mut self, label: Option<gpui::SharedString>) -> Self {
        self.dialog = true;
        self.dialog_label = label;
        self
    }

    /// Keeps Tab focus inside the popup and its owned overlays.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Keeps the positioned panel inside the anchor's layout and clip (Gravity `disablePortal`).
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    /// Focuses the supplied child when opening (Gravity `initialFocus`).
    pub fn initial_focus(mut self, handle: FocusHandle) -> Self {
        self.initial_focus = Some(handle);
        self
    }

    /// Restores focus to the supplied handle when closing (Gravity `returnFocus`).
    pub fn return_focus(mut self, handle: FocusHandle) -> Self {
        self.return_focus = OverlayFocusReturn::Target(handle);
        self
    }

    /// Set to `false` to skip focus restoration on close (Gravity `returnFocus={false}`).
    pub fn restore_focus(mut self, enabled: bool) -> Self {
        self.return_focus = OverlayFocusReturn::restore_previous(enabled);
        self
    }

    pub(super) fn focus_return(mut self, policy: OverlayFocusReturn) -> Self {
        self.return_focus = policy;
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

    /// Requests dismissal when focus leaves the trigger, panel, and its nested overlays.
    ///
    /// Enabled explicitly for non-modal popups. The destination keeps focus.
    pub fn dismiss_on_focus_out(mut self, dismiss: bool) -> Self {
        self.dismiss_on_focus_out = dismiss;
        self
    }

    pub(crate) fn contains_owned_panel(
        mut self,
        contains: impl Fn(Point<Pixels>) -> bool + 'static,
    ) -> Self {
        self.contains_owned_panel = Some(Rc::new(contains));
        self
    }

    /// Disables panel motion and fades, matching Gravity's `disableTransition`.
    pub fn disable_transition(mut self, disable_transition: bool) -> Self {
        self.disable_transition = disable_transition;
        self
    }

    pub fn keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    /// Receives opening, opened, closing, and closed notifications.
    pub fn on_transition(
        mut self,
        handler: impl Fn(OverlayTransition, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_transition = Some(Rc::new(handler));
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

    pub(crate) fn max_height(mut self, max_height: Pixels) -> Self {
        self.max_height = Some(max_height);
        self
    }

    pub(crate) fn shift_inside_viewport(mut self, padding: Pixels, cross_offset: Pixels) -> Self {
        self.viewport_shift = Some(ViewportShift {
            padding,
            cross_offset,
        });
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
        progress: f32,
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
            .bg(theme.popup_background())
            .rounded(theme.popup.border_radius)
            .shadow(theme.popup_shadows())
            .opacity(progress)
            .occlude()
            .when(!self.open, |panel| {
                panel
                    .capture_any_mouse_down(|_, _, cx| cx.stop_propagation())
                    .capture_any_mouse_up(|_, _, cx| cx.stop_propagation())
            })
            .when(self.open && self.dialog, |panel| {
                panel
                    .role(gpui::Role::Dialog)
                    .when_some(self.dialog_label.clone(), |panel, label| {
                        panel.aria_label(label)
                    })
                    .when(self.modal, |panel| {
                        panel.a11y_synthetic_children(|tree| tree.parent_node().set_modal())
                    })
            })
            .when_some(focus_handle.filter(|_| self.open), |this, handle| {
                this.track_focus(&handle)
            })
            .when_some(self.width, |this, width| this.w(width))
            .when_some(self.min_width, |this, width| this.min_w(width))
            .when_some(self.max_width, |this, width| this.max_w(width))
            .when_some(self.max_height, |this, height| this.max_h(height))
            .when(
                self.open && self.tab_after_trigger && !self.modal && !self.inline,
                |panel| panel.on_key_down(on_anchored_tab),
            );

        if self.open
            && self.dismiss_on_escape
            && let Some(handler) = self.on_dismiss.clone()
        {
            let focus_runtime = shared.clone();
            panel = panel.on_key_down(move |event, window, cx| {
                if is_escape(event) {
                    cx.stop_propagation();
                    focus_runtime.borrow_mut().focus_inside = false;
                    handler(PopupDismissReason::Escape, window, cx);
                }
            });
        }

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

        {
            let mut runtime = shared.borrow_mut();
            let handle = runtime
                .focus_handle
                .get_or_insert_with(|| cx.focus_handle())
                .clone();
            if self.open && self.modal && runtime.guards.is_none() {
                runtime.guards = Some(FocusGuards::new(&handle, window, cx));
            }
        }

        let trigger = if let Some(builder) = self.trigger_builder.clone() {
            Some(builder(self.open, window, cx))
        } else {
            self.trigger.take()
        };
        let tab_after_trigger = self.tab_after_trigger && !self.inline;
        let mut tab_order = None;
        let mut trigger =
            if !self.modal && (self.dismiss_on_focus_out || tab_after_trigger) {
                let mut runtime = shared.borrow_mut();
                let focus = runtime
                    .trigger_focus
                    .get_or_insert_with(|| cx.focus_handle())
                    .clone();
                if tab_after_trigger && self.open && trigger.is_some() {
                    tab_order = Some(
                        runtime
                            .tab_order
                            .get_or_insert_with(|| AnchoredTabOrder::new(focus.clone(), cx))
                            .clone(),
                    );
                }
                trigger.map(|trigger| {
                    div()
                        .flex()
                        .when(self.stretch_trigger, |trigger| trigger.flex_1().min_w_0())
                        .track_focus(&focus)
                        .when(tab_order.is_some(), |trigger| {
                            trigger.on_key_down(on_anchored_tab)
                        })
                        .child(trigger)
                        .children(tab_order.as_ref().map(|order| {
                            div().absolute().size_0().track_focus(&order.after_trigger)
                        }))
                        .into_any_element()
                })
            } else {
                trigger
            };
        let trigger_layout_id = trigger
            .as_mut()
            .map(|trigger| trigger.request_layout(window, cx));

        let animate = !self.disable_transition
            && (self.open || self.content_builder.is_some() || !self.content.is_empty());
        let frame = shared.borrow_mut().motion.update(
            self.open,
            animate,
            cx.background_executor().now(),
            TRANSITION_DURATION,
            OverlayEasing::EaseOut,
        );
        let progress = frame.progress;
        let moving = frame.moving;
        let motion = shared.clone();
        frame.schedule(window, move |_| motion.borrow_mut().motion.ready_to_open());
        frame.notify(self.on_transition.clone(), window, cx);

        let visible = self.open || progress > 0.0;
        let (popup, popup_layout_id) = if visible || self.keep_mounted || moving {
            with_hidden_overlay(!visible, || {
                let mut panel = self.build_panel(window, cx, &shared, progress);
                let layout = panel.request_layout(window, cx);
                (Some(panel), visible.then_some(layout))
            })
        } else {
            (None, None)
        };

        let mut style = Style {
            display: Display::Flex,
            align_items: Some(AlignItems::Start),
            ..Style::default()
        };
        if self.stretch_trigger {
            style.size.width = relative(1.0).into();
        }
        let layout_id = window.request_layout(style, trigger_layout_id, cx);

        (
            layout_id,
            PopupLayoutState {
                shared,
                trigger,
                trigger_layout_id,
                tab_order,
                popup,
                popup_layout_id,
                progress,
            },
        )
    }

    fn prepaint(
        &mut self,
        source: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        if let Some(trigger) = request_layout.trigger.as_mut() {
            trigger.prepaint(window, cx);
        }

        let anchor_bounds = self
            .anchor_to
            .as_ref()
            .and_then(|anchor| match anchor {
                PopupAnchor::Fixed(bounds) => Some(*bounds),
                PopupAnchor::Measured(bounds) => bounds.get(),
            })
            .unwrap_or_else(|| {
                request_layout
                    .trigger_layout_id
                    .map_or(bounds, |layout_id| window.layout_bounds(layout_id))
            });
        let hover_anchor = self
            .on_hover_change
            .as_ref()
            .map(|_| window.insert_hitbox(anchor_bounds, HitboxBehavior::Normal));
        let mut area = None;
        let mut inline_layer = None;
        let mut arrow_direction = None;
        let mut hover_geometry = None;

        if let Some(popup_layout_id) = request_layout.popup_layout_id {
            let viewport = viewport_bounds(window);
            window.compute_layout(popup_layout_id, viewport.size.into(), cx);
            let popup_bounds = window.layout_bounds(popup_layout_id);
            let main = self.gap
                + if self.arrow {
                    POPUP_ARROW_OFFSET
                } else {
                    px(0.0)
                };
            let boundary = if self.inline {
                viewport.intersect(&window.content_mask().bounds)
            } else {
                viewport
            };
            let geometry = PlacementGeometry {
                anchor: anchor_bounds,
                panel: popup_bounds.size,
                viewport: boundary,
                direction: direction(cx),
                offset: self
                    .viewport_shift
                    .map_or(PlacementOffset::Screen(self.offset), |shift| {
                        PlacementOffset::Cross {
                            axis: shift.cross_offset,
                            alignment: None,
                        }
                    }),
                gap: main,
                tether: POPUP_OVERFLOW_PADDING
                    + if self.arrow {
                        px(POPUP_ARROW_WIDTH)
                    } else {
                        px(0.0)
                    },
            };
            let (origin, side) = match self.viewport_shift {
                Some(shift) => geometry.resolve_inside_viewport(&self.placement, shift.padding),
                None => geometry.resolve(&self.placement),
            };
            let origin = if prefers_reduced_motion(cx) {
                origin
            } else {
                origin + side.transition_offset(request_layout.progress)
            };
            let scale = window.scale_factor();
            let origin = origin.map(|position| px((f32::from(position) * scale).round() / scale));
            arrow_direction = Some(side.arrow_direction());

            let panel_bounds = Bounds {
                origin,
                size: popup_bounds.size,
            };
            if self.open && self.safe_polygon {
                hover_geometry = Some(HoverGeometry {
                    anchor: anchor_bounds,
                    panel: panel_bounds,
                    side,
                });
            }
            let absolute_offset = origin - popup_bounds.origin + window.element_offset();
            if let Some(popup) = request_layout.popup.take() {
                let focus = self.open.then(|| {
                    let runtime = request_layout.shared.borrow();
                    LayerFocus {
                        handle: runtime.focus_handle.clone().unwrap(),
                        guards: runtime.guards.clone().filter(|_| self.modal),
                        tab_order: request_layout.tab_order.clone(),
                    }
                });
                if self.inline {
                    let layer = InlineLayer::prepaint(
                        popup,
                        panel_bounds,
                        absolute_offset,
                        focus,
                        window,
                        cx,
                    );
                    area = Some(layer.area());
                    inline_layer = Some(layer);
                } else {
                    area = Some(defer_focused_layer(
                        popup,
                        source.unwrap(),
                        panel_bounds,
                        absolute_offset,
                        layer::POPUP,
                        focus,
                        window,
                        cx,
                    ));
                }
            }
        }

        if let (Some(tab_order), Some(area)) = (&request_layout.tab_order, &area) {
            tab_order.set_area(area.clone());
        }
        let mut runtime = request_layout.shared.borrow_mut();
        runtime.anchor_bounds = Some(anchor_bounds);
        runtime.arrow_direction = arrow_direction;

        if self.open && !runtime.was_open {
            runtime.previous_focus = window.focused(cx);
            if let Some(handle) = self.initial_focus.as_ref().or_else(|| {
                (self.modal || self.focus_on_open)
                    .then_some(runtime.focus_handle.as_ref())
                    .flatten()
            }) {
                if window.is_a11y_active() {
                    let handle = handle.clone();
                    let previous = runtime.previous_focus.clone();
                    let shared = request_layout.shared.clone();
                    window.defer(cx, move |window, cx| {
                        if shared.borrow().was_open && window.focused(cx) == previous {
                            window.focus(&handle, cx);
                        }
                    });
                } else {
                    window.focus(handle, cx);
                }
            }
        } else if !self.open && runtime.was_open {
            runtime.hover.clear();
            let previous = runtime.previous_focus.take();
            let owned_focus = runtime
                .focus_handle
                .as_ref()
                .is_some_and(|root| root.contains_focused(window, cx))
                || runtime
                    .area
                    .as_ref()
                    .is_some_and(|area| area.contains_focus(window, cx))
                || runtime
                    .guards
                    .as_ref()
                    .is_some_and(|guards| guards.has_focus(window));
            if owned_focus {
                if let Some(previous) = self.return_focus.resolve(previous) {
                    window.focus(&previous, cx);
                } else {
                    window.blur(cx);
                }
            }
        }
        if !self.open || !self.modal {
            runtime.guards = None;
        }
        if !self.open || self.modal || !self.dismiss_on_focus_out {
            runtime.focus_inside = false;
        }
        runtime.was_open = self.open;
        runtime.area = area.clone();

        PopupPrepaintState {
            area,
            inline_layer,
            hover_anchor,
            hover_geometry,
        }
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
        if let Some(layer) = prepaint.inline_layer.as_mut() {
            layer.paint(window, cx);
        }

        let anchor_bounds = request_layout.shared.borrow().anchor_bounds;
        if let Some(handler) = self.on_hover_change.clone() {
            let area = prepaint.area.clone().filter(|_| self.open);
            let hover_anchor = prepaint.hover_anchor.clone();
            let geometry = prepaint.hover_geometry.take();
            let motion = request_layout.shared.clone();
            let safe_polygon = self.safe_polygon;
            let move_handler = handler.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let on_anchor = hover_anchor
                    .as_ref()
                    .is_some_and(|anchor| anchor.is_hovered(window));
                let on_panel = area
                    .as_ref()
                    .is_some_and(|area| area.contains(event.position));
                if cx.has_active_drag() {
                    motion.borrow_mut().hover.clear();
                    move_handler(PopupHover::default(), window, cx);
                } else if safe_polygon {
                    let region = motion.borrow_mut().hover.region(
                        event.position,
                        on_anchor,
                        on_panel,
                        geometry.as_ref(),
                        Instant::now(),
                    );
                    if region == HoverRegion::Travel {
                        let weak = Rc::downgrade(&motion);
                        let handler = move_handler.clone();
                        motion.borrow_mut().hover.timeout =
                            Some(window.spawn(cx, async move |cx| {
                                cx.background_executor().timer(TRAVEL_TIMEOUT).await;
                                let _ = cx.update(|window, cx| {
                                    if let Some(motion) = weak.upgrade() {
                                        motion.borrow_mut().hover.clear();
                                        handler(PopupHover::default(), window, cx);
                                    }
                                });
                            }));
                    }
                    move_handler(
                        PopupHover {
                            hovered: region != HoverRegion::Outside,
                            anchor_position: on_anchor.then_some(event.position),
                        },
                        window,
                        cx,
                    );
                } else {
                    move_handler(
                        PopupHover {
                            hovered: on_anchor || on_panel,
                            anchor_position: on_anchor.then_some(event.position),
                        },
                        window,
                        cx,
                    );
                }
            });
            let motion = request_layout.shared.clone();
            window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    motion.borrow_mut().hover.clear();
                    handler(PopupHover::default(), window, cx);
                }
            });
        }

        if !self.open {
            return;
        }
        let Some(area) = prepaint.area.clone() else {
            return;
        };

        if self.dismiss_on_click_outside {
            if let Some(handler) = self.on_dismiss.clone() {
                let contains_owned_panel = self.contains_owned_panel.clone();
                let focus_runtime = request_layout.shared.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                        return;
                    }
                    if area.contains(event.position) {
                        return;
                    }
                    if anchor_bounds.is_some_and(|bounds| bounds.contains(&event.position)) {
                        return;
                    }
                    if contains_owned_panel
                        .as_ref()
                        .is_some_and(|contains| contains(event.position))
                    {
                        return;
                    }
                    focus_runtime.borrow_mut().focus_inside = false;
                    handler(PopupDismissReason::OutsidePress, window, cx);
                });
            }
        }

        if self.dismiss_on_focus_out
            && !self.modal
            && let Some(handler) = self.on_dismiss.clone()
        {
            let weak = Rc::downgrade(&request_layout.shared);
            window.defer(cx, move |window, cx| {
                let Some(shared) = weak.upgrade() else { return };
                let dismiss = {
                    let mut runtime = shared.borrow_mut();
                    if !runtime.was_open || !window.is_window_active() {
                        return;
                    }
                    let inside = runtime
                        .trigger_focus
                        .as_ref()
                        .is_some_and(|handle| handle.contains_focused(window, cx))
                        || runtime
                            .area
                            .as_ref()
                            .is_some_and(|area| area.contains_focus(window, cx));
                    std::mem::replace(&mut runtime.focus_inside, inside) && !inside
                };
                if dismiss {
                    handler(PopupDismissReason::FocusOut, window, cx);
                }
            });
        }

        if self.dismiss_on_escape {
            if let Some(handler) = self.on_dismiss.clone() {
                let focus_runtime = request_layout.shared.clone();
                window.on_key_event(move |event: &KeyDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble && is_escape(event) {
                        cx.stop_propagation();
                        focus_runtime.borrow_mut().focus_inside = false;
                        handler(PopupDismissReason::Escape, window, cx);
                    }
                });
            }
        }
    }
}

impl PopupSide {
    fn fallbacks(self) -> [Self; 4] {
        match self {
            Self::Top => [Self::Top, Self::Bottom, Self::Left, Self::Right],
            Self::Bottom => [Self::Bottom, Self::Top, Self::Right, Self::Left],
            Self::Left => [Self::Left, Self::Right, Self::Top, Self::Bottom],
            Self::Right => [Self::Right, Self::Left, Self::Bottom, Self::Top],
        }
    }

    fn clearance(
        self,
        anchor: Bounds<Pixels>,
        panel: Size<Pixels>,
        viewport: Bounds<Pixels>,
        offset: Point<Pixels>,
        gap: Pixels,
    ) -> Pixels {
        (match self {
            Self::Top => anchor.top() - viewport.top() + offset.y - panel.height,
            Self::Bottom => viewport.bottom() - anchor.bottom() - offset.y - panel.height,
            Self::Left => anchor.left() - viewport.left() + offset.x - panel.width,
            Self::Right => viewport.right() - anchor.right() - offset.x - panel.width,
        }) - gap
            - POPUP_OVERFLOW_PADDING
    }

    fn transition_offset(self, progress: f32) -> Point<Pixels> {
        let distance = TRANSITION_DISTANCE * (1.0 - progress);
        let zero = px(0.0);
        match self {
            Self::Top => point(zero, -distance),
            Self::Bottom => point(zero, distance),
            Self::Left => point(-distance, zero),
            Self::Right => point(distance, zero),
        }
    }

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
#[cfg(test)]
fn resolve_position(
    placement: PopupPlacement,
    anchor: Bounds<Pixels>,
    popup_size: Size<Pixels>,
    offset: Point<Pixels>,
    viewport: Bounds<Pixels>,
    gap: Pixels,
    has_arrow: bool,
) -> (Point<Pixels>, PopupSide) {
    let main = gap
        + if has_arrow {
            POPUP_ARROW_OFFSET
        } else {
            px(0.0)
        };
    resolve_position_with_gap(placement, anchor, popup_size, offset, viewport, main)
}

pub(crate) fn submenu_origin(
    anchor: Bounds<Pixels>,
    popup_size: Size<Pixels>,
    viewport: Bounds<Pixels>,
    progress: f32,
    direction: Direction,
) -> Point<Pixels> {
    let anchor = Bounds {
        origin: anchor.origin - point(px(0.0), spacing::X1),
        ..anchor
    };
    let (origin, side) = resolve_position_with_gap(
        if direction.is_rtl() {
            PopupPlacement::LeftStart
        } else {
            PopupPlacement::RightStart
        },
        anchor,
        popup_size,
        Point::default(),
        viewport,
        px(3.0),
    );
    origin + side.transition_offset(progress)
}

fn resolve_position_with_gap(
    placement: PopupPlacement,
    anchor: Bounds<Pixels>,
    popup_size: Size<Pixels>,
    offset: Point<Pixels>,
    viewport: Bounds<Pixels>,
    main: Pixels,
) -> (Point<Pixels>, PopupSide) {
    PlacementGeometry {
        anchor,
        panel: popup_size,
        viewport,
        direction: Direction::Ltr,
        offset: PlacementOffset::Screen(offset),
        gap: main,
        tether: Pixels::ZERO,
    }
    .preferred(placement, Direction::Ltr)
}

fn anchor_origin(
    placement: PopupPlacement,
    anchor: Bounds<Pixels>,
    panel: Size<Pixels>,
    main: Pixels,
) -> Point<Pixels> {
    let width = panel.width;
    let height = panel.height;
    let align = placement.align();

    let cross_start =
        |align: PopupAlign, anchor_start: Pixels, anchor_end: Pixels, size: Pixels| match align {
            PopupAlign::Start => anchor_start,
            PopupAlign::Center => anchor_start + (anchor_end - anchor_start) * 0.5 - size * 0.5,
            PopupAlign::End => anchor_end - size,
        };

    match placement.side() {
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
    }
}

struct PlacementGeometry {
    anchor: Bounds<Pixels>,
    panel: Size<Pixels>,
    viewport: Bounds<Pixels>,
    direction: Direction,
    offset: PlacementOffset,
    gap: Pixels,
    tether: Pixels,
}

#[derive(Clone, Copy)]
enum PlacementOffset {
    Screen(Point<Pixels>),
    Cross {
        axis: Pixels,
        alignment: Option<Pixels>,
    },
}

impl PlacementOffset {
    fn for_placement(self, placement: PopupPlacement, direction: Direction) -> Point<Pixels> {
        let (axis, alignment) = match self {
            Self::Screen(offset) => return offset,
            Self::Cross { axis, alignment } => (axis, alignment),
        };
        let cross = match placement.align() {
            PopupAlign::Center => axis,
            PopupAlign::Start => alignment.unwrap_or(axis),
            PopupAlign::End => alignment.map_or(axis, |value| -value),
        };
        match placement.side() {
            PopupSide::Top | PopupSide::Bottom => point(
                if direction.is_rtl() { -cross } else { cross },
                Pixels::ZERO,
            ),
            PopupSide::Left | PopupSide::Right => point(Pixels::ZERO, cross),
        }
    }
}

pub(crate) fn tethered_tooltip_origin(
    strategy: &PlacementStrategy,
    anchor: Bounds<Pixels>,
    panel: Size<Pixels>,
    viewport: Bounds<Pixels>,
    gap: Pixels,
    (cross, alignment): (Pixels, Option<Pixels>),
    direction: Direction,
) -> Point<Pixels> {
    let geometry = PlacementGeometry {
        anchor,
        panel,
        viewport,
        direction,
        offset: PlacementOffset::Cross {
            axis: cross,
            alignment,
        },
        gap,
        tether: Pixels::ZERO,
    };
    match strategy {
        PlacementStrategy::Preferred(preferred) => {
            let [side, opposite, first_cross, second_cross] = preferred.side().fallbacks();
            let align = preferred.align();
            let aligned = |side| PopupPlacement::for_side(side, align);
            let alternate = |side| {
                PopupPlacement::for_side(
                    side,
                    if align == PopupAlign::Start {
                        PopupAlign::End
                    } else {
                        PopupAlign::Start
                    },
                )
            };
            if align == PopupAlign::Center {
                geometry
                    .ordered(&[
                        aligned(side),
                        aligned(opposite),
                        aligned(first_cross),
                        aligned(second_cross),
                    ])
                    .origin
            } else {
                geometry
                    .ordered(&[
                        aligned(side),
                        alternate(side),
                        aligned(opposite),
                        alternate(opposite),
                        aligned(first_cross),
                        aligned(second_cross),
                        alternate(first_cross),
                        alternate(second_cross),
                    ])
                    .origin
            }
        }
        _ => geometry.resolve(strategy).0,
    }
}

struct PlacementCandidate {
    origin: Point<Pixels>,
    placement: PopupPlacement,
    overflow: [Pixels; 3],
}

impl PlacementCandidate {
    fn ordered_rank(&self) -> (bool, Pixels) {
        let [main, cross, opposite] = self.overflow;
        let zero = px(0.0);
        if main <= zero {
            (false, cross)
        } else {
            (true, main + cross.max(zero) + opposite.max(zero))
        }
    }

    fn automatic_rank(&self) -> (bool, Pixels) {
        let [main, cross, opposite] = self.overflow;
        let zero = px(0.0);
        let overflows = main > zero
            || cross > zero
            || self.placement.align() == PopupAlign::Center && opposite > zero;
        (overflows, main)
    }
}

impl PlacementGeometry {
    fn resolve(&self, strategy: &PlacementStrategy) -> (Point<Pixels>, PopupSide) {
        let candidate = match strategy {
            PlacementStrategy::Preferred(placement) => {
                return self.preferred(*placement, self.direction);
            }
            PlacementStrategy::Physical(placement) => {
                return self.preferred(*placement, Direction::Ltr);
            }
            PlacementStrategy::Ordered(placements) => self.ordered(placements),
            PlacementStrategy::Automatic(alignment) => self.automatic(*alignment),
        };
        (candidate.origin, candidate.placement.side())
    }

    fn resolve_inside_viewport(
        &self,
        strategy: &PlacementStrategy,
        padding: Pixels,
    ) -> (Point<Pixels>, PopupSide) {
        let candidate = match strategy {
            PlacementStrategy::Ordered(placements) => Self::best_ordered(
                placements
                    .iter()
                    .map(|&placement| self.layout_candidate(placement, false)),
            ),
            PlacementStrategy::Preferred(placement) => {
                let (_, side) = self.preferred(*placement, self.direction);
                self.layout_candidate(PopupPlacement::for_side(side, placement.align()), false)
            }
            PlacementStrategy::Physical(placement) => {
                let (_, side) = self.preferred(*placement, Direction::Ltr);
                self.layout_candidate(
                    PopupPlacement::for_side(side, placement.align()).physical(self.direction),
                    false,
                )
            }
            PlacementStrategy::Automatic(alignment) => self.automatic(*alignment),
        };
        let side = candidate.placement.side();
        let offset = self
            .offset
            .for_placement(candidate.placement, self.direction);
        let mut origin = point(
            clamp(
                candidate.origin.x,
                self.viewport.left() + padding,
                self.viewport.right() - padding - self.panel.width,
            ),
            clamp(
                candidate.origin.y,
                self.viewport.top() + padding,
                self.viewport.bottom() - padding - self.panel.height,
            ),
        );

        let top = self.anchor.top() - self.panel.height;
        let left = self.anchor.left() - self.panel.width;
        let right = self.anchor.right();
        let bottom = self.anchor.bottom();
        match side {
            PopupSide::Top | PopupSide::Bottom => {
                origin.x = clamp(origin.x, left, right);
                origin.y = if side == PopupSide::Top {
                    clamp(origin.y, top - self.gap + offset.y, bottom)
                } else {
                    clamp(origin.y, top, bottom + self.gap + offset.y)
                };
            }
            PopupSide::Left | PopupSide::Right => {
                origin.x = if side == PopupSide::Left {
                    clamp(origin.x, left - self.gap + offset.x, right)
                } else {
                    clamp(origin.x, left, right + self.gap + offset.x)
                };
                origin.y = clamp(origin.y, top, bottom);
            }
        }
        (origin, side)
    }

    fn preferred(
        &self,
        placement: PopupPlacement,
        direction: Direction,
    ) -> (Point<Pixels>, PopupSide) {
        let placement_for_side = |side| PopupPlacement::for_side(side, placement.align());
        let offset_for_side = |side| {
            self.offset
                .for_placement(placement_for_side(side), direction)
        };
        let clearance = |side: PopupSide| {
            side.clearance(
                self.anchor,
                self.panel,
                self.viewport,
                offset_for_side(side),
                self.gap,
            )
        };
        let [mut side, opposite, first_cross, second_cross] = placement.side().fallbacks();
        let mut remaining = clearance(side);
        for candidate in [opposite, first_cross, second_cross] {
            if remaining >= Pixels::ZERO {
                break;
            }
            let space = clearance(candidate);
            if space > remaining {
                side = candidate;
                remaining = space;
            }
        }
        let physical = placement_for_side(side).physical(direction);
        let origin =
            anchor_origin(physical, self.anchor, self.panel, self.gap) + offset_for_side(side);
        let padding = POPUP_OVERFLOW_PADDING;
        (
            point(
                clamp(
                    origin.x,
                    self.viewport.left() + padding,
                    self.viewport.right() - padding - self.panel.width,
                ),
                clamp(
                    origin.y,
                    self.viewport.top() + padding,
                    self.viewport.bottom() - padding - self.panel.height,
                ),
            ),
            side,
        )
    }

    fn ordered(&self, placements: &[PopupPlacement]) -> PlacementCandidate {
        Self::best_ordered(
            placements
                .iter()
                .map(|&placement| self.candidate(placement)),
        )
    }

    fn best_ordered(
        mut candidates: impl Iterator<Item = PlacementCandidate>,
    ) -> PlacementCandidate {
        let mut best = candidates.next().unwrap();
        for candidate in candidates {
            if best.overflow.iter().all(|overflow| *overflow <= px(0.0)) {
                break;
            }
            if candidate
                .overflow
                .iter()
                .all(|overflow| *overflow <= px(0.0))
            {
                return candidate;
            }
            if candidate.ordered_rank() < best.ordered_rank() {
                best = candidate;
            }
        }
        best
    }

    fn automatic(&self, alignment: PopupAutoAlignment) -> PlacementCandidate {
        const SIDES: [PopupSide; 4] = [
            PopupSide::Top,
            PopupSide::Right,
            PopupSide::Bottom,
            PopupSide::Left,
        ];
        let alignments: &[_] = match alignment {
            PopupAutoAlignment::Center => &[PopupAlign::Center],
            PopupAutoAlignment::Start => &[PopupAlign::Start, PopupAlign::End],
            PopupAutoAlignment::End => &[PopupAlign::End, PopupAlign::Start],
        };
        alignments
            .iter()
            .flat_map(|&alignment| SIDES.map(|side| PopupPlacement::for_side(side, alignment)))
            .map(|placement| self.candidate(placement))
            .min_by(|left, right| {
                left.automatic_rank()
                    .partial_cmp(&right.automatic_rank())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap()
    }

    fn candidate(&self, placement: PopupPlacement) -> PlacementCandidate {
        self.layout_candidate(placement, true)
    }

    fn layout_candidate(
        &self,
        placement: PopupPlacement,
        shift_alignment: bool,
    ) -> PlacementCandidate {
        let side = placement.side();
        let aligns_horizontally = matches!(side, PopupSide::Top | PopupSide::Bottom);
        let offset = self.offset.for_placement(placement, self.direction);
        let physical = placement.physical(self.direction);
        let mut origin = anchor_origin(physical, self.anchor, self.panel, self.gap) + offset;
        let padding = POPUP_OVERFLOW_PADDING;
        let (cross, anchor_start, anchor_end, panel_extent, viewport_start, viewport_end) =
            if aligns_horizontally {
                (
                    &mut origin.x,
                    self.anchor.left(),
                    self.anchor.right(),
                    self.panel.width,
                    self.viewport.left() + padding,
                    self.viewport.right() - padding,
                )
            } else {
                (
                    &mut origin.y,
                    self.anchor.top(),
                    self.anchor.bottom(),
                    self.panel.height,
                    self.viewport.top() + padding,
                    self.viewport.bottom() - padding,
                )
            };
        if shift_alignment {
            *cross = clamp(*cross, viewport_start, viewport_end - panel_extent);
            *cross = clamp(
                *cross,
                anchor_start - panel_extent + self.tether,
                anchor_end - self.tether,
            );
        }
        let mut cross_overflows = [
            viewport_start - *cross,
            *cross + panel_extent - viewport_end,
        ];
        if (physical.align() == PopupAlign::Start) != (anchor_end - anchor_start > panel_extent) {
            cross_overflows.swap(0, 1);
        }
        PlacementCandidate {
            origin,
            placement,
            overflow: [
                -side.clearance(self.anchor, self.panel, self.viewport, offset, self.gap),
                cross_overflows[0],
                cross_overflows[1],
            ],
        }
    }
}

fn clamp(value: Pixels, min: Pixels, max: Pixels) -> Pixels {
    if max < min {
        min
    } else {
        value.max(min).min(max)
    }
}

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
    let width = f32::from(theme.popup.border_width);
    let radius = theme.popup.border_radius;
    let inner = (width < POPUP_ARROW_HEIGHT + 1.0)
        .then(|| arch_geometry(bounds, anchor, direction, radius, 1.0 - width));
    if width > 0.0 {
        paint_arch(
            window,
            arch_geometry(bounds, anchor, direction, radius, 1.0),
            inner,
            theme.popup_border().into(),
        );
    }
    if let Some(inner) = inner {
        paint_arch(window, inner, None, theme.popup_background().into());
    }
}

/// The two quadratic curves of the arrow arch, in window coordinates.
#[derive(Clone, Copy)]
struct ArchGeometry {
    base_start: Point<Pixels>,
    tip: Point<Pixels>,
    base_end: Point<Pixels>,
    control_start: Point<Pixels>,
    control_end: Point<Pixels>,
}

fn paint_arch(window: &mut Window, arch: ArchGeometry, cutout: Option<ArchGeometry>, color: Hsla) {
    let mut builder = PathBuilder::fill();
    for geometry in [Some(arch), cutout].into_iter().flatten() {
        builder.move_to(geometry.base_start);
        builder.curve_to(geometry.tip, geometry.control_start);
        builder.curve_to(geometry.base_end, geometry.control_end);
        builder.close();
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

// The two clipped circles in Popup.scss form a dome, approximated here by quadratic curves.
fn arch_geometry(
    content: Bounds<Pixels>,
    anchor: Bounds<Pixels>,
    direction: ArrowDirection,
    radius: Pixels,
    grow: f32,
) -> ArchGeometry {
    let half = px(POPUP_ARROW_WIDTH * 0.5 + grow);
    let depth = px(POPUP_ARROW_HEIGHT + grow);
    let margin = px(POPUP_ARROW_WIDTH * 0.5) + radius;
    let x_margin = margin.min(content.size.width * 0.5);
    let y_margin = margin.min(content.size.height * 0.5);
    let center_x = clamp(
        anchor.left() + anchor.size.width * 0.5,
        content.left() + x_margin,
        content.right() - x_margin,
    );
    let center_y = clamp(
        anchor.top() + anchor.size.height * 0.5,
        content.top() + y_margin,
        content.bottom() - y_margin,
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
    use crate::components::overlay::OverlayMotion;
    use gpui::{Bounds, size};

    fn bounds(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(w), px(h)),
        }
    }

    fn progress(motion: &mut OverlayMotion, open: bool, animate: bool, at: Instant) -> f32 {
        motion.progress(
            open,
            animate,
            at,
            TRANSITION_DURATION,
            OverlayEasing::EaseOut,
        )
    }

    #[test]
    fn popup_motion_reverses_from_current_progress() {
        let mut motion = OverlayMotion::default();
        let now = Instant::now();
        let half = now + TRANSITION_DURATION / 2;
        assert_eq!(progress(&mut motion, true, true, now), 0.0);

        let partial = progress(&mut motion, false, true, half);
        assert!((0.68..0.69).contains(&partial));
        assert_eq!(progress(&mut motion, true, true, half), partial);
        assert_eq!(
            progress(&mut motion, true, true, half + TRANSITION_DURATION),
            1.0
        );
        assert!(!motion.is_transitioning());
    }

    #[test]
    fn popup_motion_fades_out_after_close() {
        let mut motion = OverlayMotion::default();
        let start = Instant::now();
        let close = start + TRANSITION_DURATION;
        progress(&mut motion, true, true, start);

        assert_eq!(progress(&mut motion, false, true, close), 1.0);
        assert!((0.31..0.32).contains(&progress(
            &mut motion,
            false,
            true,
            close + TRANSITION_DURATION / 2
        )));
        assert_eq!(
            progress(&mut motion, false, true, close + TRANSITION_DURATION),
            0.0
        );
        assert!(!motion.is_transitioning());
    }

    #[test]
    fn popup_motion_can_settle_immediately() {
        let mut motion = OverlayMotion::default();
        let now = Instant::now();
        assert_eq!(progress(&mut motion, true, true, now), 0.0);
        assert_eq!(progress(&mut motion, true, false, now), 1.0);
        assert_eq!(progress(&mut motion, false, false, now), 0.0);
        assert!(!motion.is_transitioning());
    }

    #[test]
    fn placement_names_match_floating_ui() {
        for (anchor, placement) in [
            (Anchor::TopCenter, PopupPlacement::Bottom),
            (Anchor::BottomCenter, PopupPlacement::Top),
            (Anchor::LeftCenter, PopupPlacement::Right),
            (Anchor::RightCenter, PopupPlacement::Left),
        ] {
            assert_eq!(PopupPlacement::from_anchor(anchor), placement);
        }
        for placement in PopupPlacement::ALL {
            assert!(!placement.name().is_empty());
        }
        assert_eq!(PopupPlacement::BottomStart.name(), "bottom-start");
        assert_eq!(
            PopupPlacement::from_anchor(Anchor::TopLeft),
            PopupPlacement::BottomStart
        );
        assert_eq!(
            PopupPlacement::from_anchor(Anchor::BottomRight),
            PopupPlacement::TopEnd
        );
    }

    #[test]
    fn submenu_flips_left_and_keeps_padding_at_the_top_edge() {
        let origin = submenu_origin(
            bounds(190.0, 1.0, 40.0, 28.0),
            size(px(90.0), px(80.0)),
            bounds(0.0, 0.0, 250.0, 200.0),
            1.0,
            Direction::Ltr,
        );
        assert_eq!(origin, point(px(97.0), px(4.0)));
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
            DEFAULT_POPUP_OFFSET,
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
            DEFAULT_POPUP_OFFSET,
            false,
        );
        assert_eq!(side, PopupSide::Top);
        assert_eq!(origin, point(px(100.0), px(426.0)));
        assert_eq!(side.transition_offset(0.0), point(px(0.0), px(-10.0)));
        assert_eq!(side.transition_offset(1.0), Point::default());
    }

    #[test]
    fn checks_perpendicular_sides_before_covering_the_anchor() {
        let anchor = bounds(26., 85., 32., 30.);
        let viewport = bounds(0., 0., 320., 200.);
        let (origin, side) = resolve_position(
            PopupPlacement::BottomStart,
            anchor,
            size(px(110.), px(125.)),
            Point::default(),
            viewport,
            DEFAULT_POPUP_OFFSET,
            false,
        );
        assert_eq!(side, PopupSide::Right);
        assert_eq!(origin, point(px(62.), px(71.)));
    }

    #[test]
    fn includes_offset_before_choosing_a_side_and_applying_padding() {
        let (origin, side) = resolve_position(
            PopupPlacement::BottomEnd,
            bounds(260., 106., 40., 28.),
            size(px(65.), px(48.)),
            point(px(50.), px(30.)),
            bounds(0., 0., 320., 200.),
            DEFAULT_POPUP_OFFSET,
            false,
        );
        assert_eq!(side, PopupSide::Top);
        assert_eq!(origin, point(px(251.), px(84.)));
    }

    #[test]
    fn configured_gap_is_preserved_when_the_popup_flips() {
        let (origin, side) = resolve_position(
            PopupPlacement::BottomStart,
            bounds(100., 145., 30., 28.),
            size(px(130.), px(50.)),
            Point::default(),
            bounds(0., 0., 320., 200.),
            px(50.),
            true,
        );
        assert_eq!(side, PopupSide::Top);
        assert_eq!(origin, point(px(100.), px(37.)));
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
            DEFAULT_POPUP_OFFSET,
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
            DEFAULT_POPUP_OFFSET,
            false,
        );
        assert_eq!(origin.x, px(800.0 - 4.0 - 200.0));
    }

    #[test]
    fn rtl_mirrors_inline_placements_and_retains_physical_corners() {
        let geometry = PlacementGeometry {
            anchor: bounds(350.0, 100.0, 100.0, 28.0),
            panel: size(px(160.0), px(32.0)),
            viewport: bounds(0.0, 0.0, 800.0, 600.0),
            direction: Direction::Rtl,
            offset: PlacementOffset::Screen(Point::default()),
            gap: DEFAULT_POPUP_OFFSET,
            tether: POPUP_OVERFLOW_PADDING,
        };
        let placement = PopupPlacement::BottomStart;
        assert_eq!(
            geometry.resolve(&PlacementStrategy::Preferred(placement)).0,
            point(px(290.0), px(132.0))
        );
        assert_eq!(
            geometry.resolve(&PlacementStrategy::Physical(placement)).0,
            point(px(350.0), px(132.0))
        );
        assert_eq!(
            geometry
                .resolve(&PlacementStrategy::Ordered(vec![PopupPlacement::BottomEnd]))
                .0,
            point(px(350.0), px(132.0))
        );
    }

    #[test]
    fn viewport_shift_keeps_a_tall_select_visible_from_both_directions() {
        for (direction, x) in [(Direction::Ltr, 119.0), (Direction::Rtl, 117.0)] {
            let geometry = PlacementGeometry {
                anchor: bounds(118.0, 214.0, 173.0, 28.0),
                panel: size(px(173.0), px(414.0)),
                viewport: bounds(0.0, 0.0, 410.0, 460.0),
                direction,
                offset: PlacementOffset::Cross {
                    axis: px(1.0),
                    alignment: None,
                },
                gap: DEFAULT_POPUP_OFFSET,
                tether: POPUP_OVERFLOW_PADDING,
            };
            let (origin, side) = geometry.resolve_inside_viewport(
                &PlacementStrategy::Ordered(vec![
                    PopupPlacement::BottomStart,
                    PopupPlacement::BottomEnd,
                    PopupPlacement::TopStart,
                    PopupPlacement::TopEnd,
                ]),
                px(10.0),
            );
            assert_eq!(origin, point(px(x), px(36.0)));
            assert_eq!(side, PopupSide::Bottom);
        }
    }

    #[test]
    fn ordered_fallback_preserves_the_declared_side_and_alignment() {
        let geometry = PlacementGeometry {
            anchor: bounds(375.0, 169.0, 100.0, 28.0),
            panel: size(px(234.0), px(260.0)),
            viewport: bounds(0.0, 0.0, 900.0, 380.0),
            direction: Direction::Ltr,
            offset: PlacementOffset::Screen(Point::default()),
            gap: DEFAULT_POPUP_OFFSET,
            tether: POPUP_OVERFLOW_PADDING,
        };
        let strategy = PlacementStrategy::Ordered(vec![
            PopupPlacement::BottomStart,
            PopupPlacement::LeftEnd,
            PopupPlacement::RightStart,
        ]);
        assert_eq!(
            geometry.resolve(&strategy),
            (point(px(137.0), px(4.0)), PopupSide::Left)
        );
    }

    #[test]
    fn automatic_placement_prefers_the_side_with_the_most_space() {
        let geometry = PlacementGeometry {
            anchor: bounds(168.0, 160.0, 100.0, 28.0),
            panel: size(px(120.0), px(60.0)),
            viewport: bounds(0.0, 0.0, 850.0, 420.0),
            direction: Direction::Ltr,
            offset: PlacementOffset::Screen(Point::default()),
            gap: DEFAULT_POPUP_OFFSET,
            tether: POPUP_OVERFLOW_PADDING,
        };
        let strategy = PlacementStrategy::Automatic(PopupAutoAlignment::End);
        assert_eq!(
            geometry.resolve(&strategy),
            (point(px(272.0), px(128.0)), PopupSide::Right)
        );
    }

    #[test]
    fn arrow_points_towards_the_anchor() {
        let content = bounds(100.0, 100.0, 200.0, 100.0);
        let anchor = bounds(150.0, 40.0, 100.0, 28.0);
        // The popup sits below the anchor; the arrow base lies on the popup top edge and the tip
        // protrudes above it by `POPUP_ARROW_HEIGHT`.
        let arrow = arch_geometry(
            content,
            anchor,
            ArrowDirection::Up,
            POPUP_BORDER_RADIUS,
            0.0,
        );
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
        let inner = arch_geometry(
            content,
            anchor,
            ArrowDirection::Up,
            POPUP_BORDER_RADIUS,
            0.0,
        );
        let outer = arch_geometry(
            content,
            anchor,
            ArrowDirection::Up,
            POPUP_BORDER_RADIUS,
            1.0,
        );
        assert_eq!(outer.tip.y, inner.tip.y - px(1.0));
        assert_eq!(outer.base_start.x, inner.base_start.x - px(1.0));
        assert_eq!(outer.base_end.x, inner.base_end.x + px(1.0));
    }
}
