//! Gravity [`Drawer`] — a side panel that slides in over the veiled app.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Drawer/` (`Drawer.tsx`, `DrawerItem.tsx`,
//! `Drawer.scss`): a full-window veil with a panel attached to one edge
//! ([`DrawerPlacement`]), `--g-color-base-background` panel background, and the modal-style
//! focus/dismiss behaviour of the underlying [`crate::Modal`] (Escape, backdrop click, focus
//! save/restore).
//!
//! # Public API
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Drawer, DrawerPlacement, Text};
//! # fn build() -> impl gpui::IntoElement {
//! Drawer::new("settings")
//!     .open(true)
//!     .placement(DrawerPlacement::Right)
//!     .size(gpui::px(400.0))
//!     .on_close(|_window, _cx| { /* set open = false and re-render */ })
//!     .child(Text::new("Drawer content"))
//! # }
//! ```
//!
//! The default drawer covers the window. Use [`Drawer::container`] for Gravity's inline variant.
//!
//! # Deviations from the web component
//!
//! * Browser ARIA attributes have no GPUI equivalent.
//! * `disableLayer` is irrelevant (there is no layer manager).

use std::{fmt, rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Bounds, ContentMask, CursorStyle, DispatchPhase, Element, ElementId, Entity,
    FocusHandle, GlobalElementId, Hsla, InspectorElementId, IntoElement, KeyDownEvent, LayoutId,
    MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, RenderOnce, Size,
    Style, Window, canvas, div, prelude::*, px,
};

use crate::components::overlay::{
    FloatingMotion, InlineLayer, LayerFocus, OverlayEasing, OverlayFocusOptions,
    OverlayFocusReturn, OverlayScope, OverlayTransition, TransitionHandler, is_escape, layer,
    overlay_is_hidden, prefers_reduced_motion, sync_overlay_focus, window_layer,
    with_hidden_overlay,
};
use crate::components::scroll_container::{ScrollAxes, ScrollContainerState};
use crate::components::scrollbar::focused_two_axis_scroll_on_key;
use crate::theme::{ActiveTheme, Direction, direction};

/// Gravity's default drawer size (`DRAWER_ITEM_INITIAL_SIZE`).
pub const DRAWER_DEFAULT_SIZE: Pixels = px(400.0);

const MIN_SIZE: Pixels = px(200.0);
const MAX_SIZE: Pixels = px(800.0);
const RESIZER_SIZE: Pixels = px(8.0);
const SLIDE_DURATION: Duration = Duration::from_millis(300);

/// The edge a [`Drawer`] is attached to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerPlacement {
    /// Anchor to the inline start (Gravity `left`, the default).
    #[default]
    Left,
    /// Anchor to the inline end (Gravity `right`).
    Right,
    /// Drop down from the top.
    Top,
    /// Rise up from the bottom.
    Bottom,
}

impl DrawerPlacement {
    /// The Gravity CSS name (`left`, `right`, `top`, `bottom`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }

    fn is_horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    fn physical_edge(self, direction: Direction) -> Self {
        match self {
            Self::Left if direction.is_rtl() => Self::Right,
            Self::Right if direction.is_rtl() => Self::Left,
            _ => self,
        }
    }

    fn coordinate(self, point: Point<Pixels>) -> Pixels {
        if self.is_horizontal() {
            point.x
        } else {
            point.y
        }
    }

    fn resize_delta(self, start: Pixels, current: Pixels) -> Pixels {
        match self {
            Self::Left | Self::Top => current - start,
            Self::Right | Self::Bottom => start - current,
        }
    }
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type ResizeHandler = Rc<dyn Fn(Pixels, &mut Window, &mut App) + 'static>;

#[derive(Clone, Copy)]
struct ResizeDrag {
    placement: DrawerPlacement,
    edge: DrawerPlacement,
    pointer: Pixels,
    initial_size: Pixels,
    size: Pixels,
}

#[derive(Default)]
struct DrawerResizeState {
    size: Option<Pixels>,
    controlled_size: Option<Pixels>,
    drag: Option<ResizeDrag>,
    viewport: Option<Size<Pixels>>,
}

#[derive(Clone)]
struct DrawerResizer {
    state: Entity<DrawerResizeState>,
    range: (Pixels, Pixels),
    controlled_size: Option<Pixels>,
    on_resize: Option<ResizeHandler>,
    on_end: Option<ResizeHandler>,
}

impl DrawerResizer {
    fn update(
        &self,
        position: Option<Point<Pixels>>,
        finish: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let Some(drag) = self.state.read(cx).drag else {
            return false;
        };
        let (min, max) = self.range;
        let size = position.map_or(drag.size, |position| {
            let delta = drag
                .edge
                .resize_delta(drag.pointer, drag.edge.coordinate(position));
            (drag.initial_size + delta).clamp(min, max)
        });
        if finish || size != drag.size {
            self.state.update(cx, |state, _| {
                if finish {
                    state.size = Some(self.controlled_size.unwrap_or(size));
                    state.drag = None;
                } else if let Some(drag) = &mut state.drag {
                    drag.size = size;
                }
            });
            if size != drag.size
                && let Some(handler) = &self.on_resize
            {
                handler(size, window, cx);
            }
            if finish && let Some(handler) = &self.on_end {
                handler(size, window, cx);
            }
            window.refresh();
        }
        true
    }

    fn listen(self) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let movement = self.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    let pressed = event.pressed_button == Some(MouseButton::Left);
                    if phase == DispatchPhase::Capture
                        && movement.update(pressed.then_some(event.position), !pressed, window, cx)
                    {
                        cx.stop_propagation();
                    }
                });
                let release = self.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture
                        && event.button == MouseButton::Left
                        && release.update(Some(event.position), true, window, cx)
                    {
                        cx.stop_propagation();
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }
}

/// A Gravity drawer (side panel).
#[derive(IntoElement)]
pub struct Drawer {
    id: String,
    open: bool,
    on_close: Option<CloseHandler>,
    placement: DrawerPlacement,
    container: Option<Bounds<Pixels>>,
    size: Option<Pixels>,
    auto_size: bool,
    resizable: bool,
    min_size: Pixels,
    max_size: Pixels,
    on_resize_start: Option<ResizeHandler>,
    on_resize: Option<ResizeHandler>,
    on_resize_end: Option<ResizeHandler>,
    hide_veil: bool,
    trap_focus: bool,
    initial_focus: Option<FocusHandle>,
    return_focus: OverlayFocusReturn,
    accessibility_label: Option<gpui::SharedString>,
    keep_mounted: bool,
    disable_transition: bool,
    on_transition: Option<TransitionHandler>,
    dismissible: bool,
    close_on_escape: bool,
    scrollable: bool,
    children: Vec<AnyElement>,
}

impl fmt::Debug for Drawer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Drawer")
            .field("id", &self.id)
            .field("open", &self.open)
            .field("placement", &self.placement)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl Drawer {
    /// A drawer with the given `id` (used for element and focus state ids).
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            open: false,
            on_close: None,
            placement: DrawerPlacement::Left,
            container: None,
            size: None,
            auto_size: false,
            resizable: false,
            min_size: MIN_SIZE,
            max_size: MAX_SIZE,
            on_resize_start: None,
            on_resize: None,
            on_resize_end: None,
            hide_veil: false,
            trap_focus: true,
            initial_focus: None,
            return_focus: OverlayFocusReturn::Previous,
            accessibility_label: None,
            keep_mounted: false,
            disable_transition: false,
            on_transition: None,
            dismissible: true,
            close_on_escape: true,
            scrollable: false,
            children: Vec::new(),
        }
    }

    /// Controlled visibility (Gravity `open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<gpui::SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn return_focus(mut self, handle: FocusHandle) -> Self {
        self.return_focus = OverlayFocusReturn::Target(handle);
        self
    }

    pub fn restore_focus(mut self, enabled: bool) -> Self {
        self.return_focus = OverlayFocusReturn::restore_previous(enabled);
        self
    }

    /// Called when the drawer wants to close (Escape or a veil click). The drawer does not close
    /// itself — update [`Drawer::open`] and re-render.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// The edge the panel is attached to (Gravity `placement`, default `left`).
    pub fn placement(mut self, placement: DrawerPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Positions the drawer and veil within measured window-space bounds (Gravity `disablePortal`).
    pub fn container(mut self, bounds: Bounds<Pixels>) -> Self {
        self.container = Some(bounds);
        self
    }

    /// The panel width (left/right) or height (top/bottom) in pixels.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.auto_size = false;
        self.size = Some(size.into());
        self
    }

    pub fn auto_size(mut self) -> Self {
        self.auto_size = true;
        self.size = None;
        self
    }

    /// Shows the drag handle on the exposed edge (Gravity `resizable`).
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Minimum content size while resizable (Gravity `minSize`).
    pub fn min_size(mut self, size: impl Into<Pixels>) -> Self {
        self.min_size = size.into();
        self
    }

    /// Maximum content size while resizable (Gravity `maxSize`).
    pub fn max_size(mut self, size: impl Into<Pixels>) -> Self {
        self.max_size = size.into();
        self
    }

    /// Reports the content size at the start of a pointer resize.
    pub fn on_resize_start(
        mut self,
        handler: impl Fn(Pixels, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_resize_start = Some(Rc::new(handler));
        self
    }

    /// Reports size changes during a drag or when the viewport becomes smaller than the drawer.
    pub fn on_resize(mut self, handler: impl Fn(Pixels, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize = Some(Rc::new(handler));
        self
    }

    /// Reports the final size after a drag or a viewport resize that constrains the drawer.
    pub fn on_resize_end(
        mut self,
        handler: impl Fn(Pixels, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_resize_end = Some(Rc::new(handler));
        self
    }

    /// Hide the veil and leave controls outside the drawer interactive (Gravity `hideVeil`).
    pub fn hide_veil(mut self, hide_veil: bool) -> Self {
        self.hide_veil = hide_veil;
        self
    }

    /// Keep Tab inside the drawer (the inverse of Gravity `disableModal`).
    pub fn trap_focus(mut self, trap: bool) -> Self {
        self.trap_focus = trap;
        self
    }

    /// Focus a control inside the drawer when it opens.
    pub fn initial_focus(mut self, handle: FocusHandle) -> Self {
        self.initial_focus = Some(handle);
        self
    }

    /// Retain the drawer content and its state while closed (Gravity `keepMounted`).
    pub fn keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    /// Skip the slide and veil transition (Gravity `disableTransition`).
    pub fn disable_transition(mut self, disable_transition: bool) -> Self {
        self.disable_transition = disable_transition;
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

    /// Whether a click on the veil closes the drawer (Gravity `disableOutsideClick`, inverted).
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Whether Escape closes the drawer (Gravity `disableEscapeKeyDown`, inverted).
    pub fn close_on_escape(mut self, close_on_escape: bool) -> Self {
        self.close_on_escape = close_on_escape;
        self
    }

    /// Scroll overflowing content in both axes (Gravity `contentOverflow: 'auto'`).
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            on_close,
            placement,
            container,
            size,
            auto_size,
            resizable,
            min_size,
            max_size,
            on_resize_start,
            on_resize,
            on_resize_end,
            hide_veil,
            trap_focus,
            initial_focus,
            return_focus,
            accessibility_label,
            keep_mounted,
            disable_transition,
            on_transition,
            dismissible,
            close_on_escape,
            scrollable,
            children,
        } = self;

        let auto_size = auto_size && !resizable;
        let hidden_by_ancestor = overlay_is_hidden();
        let keep_mounted = keep_mounted || (hidden_by_ancestor && open);
        let open = open && !hidden_by_ancestor;
        let focus = sync_overlay_focus(
            ElementId::Name(format!("{id}-focus").into()),
            open,
            OverlayFocusOptions {
                trap: trap_focus,
                initial: initial_focus,
                return_to: return_focus,
            },
            window,
            cx,
        );

        let motion =
            window.use_keyed_state(ElementId::Name(format!("{id}-slide").into()), cx, |_, _| {
                FloatingMotion::default()
            });
        let frame = motion.update(cx, |motion, cx| {
            motion.update(
                open,
                !hidden_by_ancestor && !disable_transition && (open || !children.is_empty()),
                cx.background_executor().now(),
                SLIDE_DURATION,
                OverlayEasing::Ease,
            )
        });
        frame.schedule(window, move |cx| {
            motion.update(cx, |motion, _| motion.ready_to_open())
        });
        let progress = frame.progress;
        let visible = open || progress > 0.0;
        let keep_mounted = keep_mounted || frame.moving;
        frame.notify(on_transition, window, cx);

        let direction = direction(cx);
        let edge = placement.physical_edge(direction);
        let resize_state = if resizable {
            let state = window.use_keyed_state(
                ElementId::Name(format!("{id}-resize").into()),
                cx,
                |_, _| DrawerResizeState::default(),
            );
            let current = state.read(cx);
            let drag_changed = current
                .drag
                .is_some_and(|drag| !open || drag.placement != placement || drag.edge != edge);
            if drag_changed || (!visible && current.viewport.is_some()) {
                state.update(cx, |state, _| {
                    if drag_changed {
                        state.drag = None;
                    }
                    if !visible {
                        state.viewport = None;
                    }
                });
            }
            Some(state)
        } else {
            None
        };
        if !visible && !keep_mounted {
            return div().into_any_element();
        }

        let mut content_size = size.unwrap_or(DRAWER_DEFAULT_SIZE);
        let mut resizer = None;
        let gutter = if resizable { RESIZER_SIZE } else { px(0.0) };
        let theme = cx.theme();
        let veil = Hsla::from(theme.color.sfx_veil).opacity(progress);
        let rail_color = theme.color.base_generic;
        let handle_color = theme.color.line_generic;
        let handle_hover = theme.color.line_generic_hover;
        let panel_background = theme.color.base_background;
        let shadow = theme.shadows.float.clone();

        let viewport = container.map_or_else(|| window.viewport_size(), |bounds| bounds.size);
        let extent = if placement.is_horizontal() {
            viewport.width
        } else {
            viewport.height
        };
        let space = (extent - gutter).max(Pixels::ZERO);
        if let Some(state) = resize_state {
            let max = max_size.clamp(Pixels::ZERO, space);
            let min = min_size.clamp(px(0.0), max);
            let current = state.read(cx);
            let controlled_size_changed = current.drag.is_none() && current.controlled_size != size;
            let internal_size = if controlled_size_changed {
                size.or(current.size)
            } else {
                current.size
            }
            .unwrap_or(DRAWER_DEFAULT_SIZE);
            let viewport_changed = visible && current.viewport != Some(viewport);
            let constrained =
                viewport_changed && current.viewport.is_some() && space < internal_size;
            let internal_size = if constrained { space } else { internal_size };
            if viewport_changed || controlled_size_changed {
                state.update(cx, |state, _| {
                    state.viewport = visible.then_some(viewport);
                    state.size = Some(internal_size);
                    if controlled_size_changed {
                        state.controlled_size = size;
                    }
                });
            }
            if constrained && (on_resize.is_some() || on_resize_end.is_some()) {
                let resize = on_resize.clone();
                let end = on_resize_end.clone();
                window.defer(cx, move |window, cx| {
                    if let Some(resize) = resize {
                        resize(space, window, cx);
                    }
                    if let Some(end) = end {
                        end(space, window, cx);
                    }
                });
            }
            content_size = state
                .read(cx)
                .drag
                .map_or_else(|| size.unwrap_or(internal_size), |drag| drag.size)
                .clamp(min, max);

            let mut rail = div()
                .id(ElementId::Name(format!("{id}-resize-handle").into()))
                .absolute()
                .group(format!("{id}-resize-group"))
                .flex()
                .items_center()
                .justify_center()
                .bg(rail_color)
                .cursor(if placement.is_horizontal() {
                    CursorStyle::ResizeLeftRight
                } else {
                    CursorStyle::ResizeUpDown
                })
                .child(
                    div()
                        .w(if placement.is_horizontal() {
                            px(2.0)
                        } else {
                            px(28.0)
                        })
                        .h(if placement.is_horizontal() {
                            px(28.0)
                        } else {
                            px(2.0)
                        })
                        .rounded(px(2.0))
                        .bg(handle_color)
                        .group_hover(format!("{id}-resize-group"), |style| style.bg(handle_hover)),
                );
            rail = match edge {
                DrawerPlacement::Left => rail.top_0().bottom_0().right_0().w(gutter),
                DrawerPlacement::Right => rail.top_0().bottom_0().left_0().w(gutter),
                DrawerPlacement::Top => rail.left_0().right_0().bottom_0().h(gutter),
                DrawerPlacement::Bottom => rail.left_0().right_0().top_0().h(gutter),
            };
            if open {
                let drag_state = state.clone();
                rail = rail
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        drag_state.update(cx, |state, _| {
                            state.drag = Some(ResizeDrag {
                                placement,
                                edge,
                                pointer: edge.coordinate(event.position),
                                initial_size: content_size,
                                size: content_size,
                            });
                        });
                        window.prevent_default();
                        cx.stop_propagation();
                        if let Some(handler) = &on_resize_start {
                            handler(content_size, window, cx);
                        }
                        window.refresh();
                    })
                    .child(
                        DrawerResizer {
                            state,
                            range: (min, max),
                            controlled_size: size,
                            on_resize,
                            on_end: on_resize_end,
                        }
                        .listen(),
                    );
            }
            resizer = Some(rail);
        }

        let panel_size = content_size.min(space) + gutter;
        let fade_panel = progress < 1.0 && prefers_reduced_motion(cx);
        let shift = if fade_panel { 0.0 } else { progress - 1.0 };
        let mut panel = div()
            .id(ElementId::Name(format!("{id}-panel").into()))
            .absolute()
            .bg(panel_background)
            .when(fade_panel, |panel| panel.opacity(progress))
            .occlude()
            .flex()
            .flex_col()
            .when(hide_veil, |panel| panel.shadow(shadow))
            .when(open, |panel| {
                panel
                    .track_focus(&focus.surface)
                    .role(gpui::Role::Dialog)
                    .when_some(accessibility_label, |panel, label| panel.aria_label(label))
                    .when(trap_focus, |panel| {
                        panel.a11y_synthetic_children(|tree| tree.parent_node().set_modal())
                    })
            })
            .when(!open, |panel| {
                panel
                    .capture_any_mouse_down(|_, _, cx| cx.stop_propagation())
                    .capture_any_mouse_up(|_, _, cx| cx.stop_propagation())
            });

        panel = if auto_size {
            let shift = gpui::relative(shift);
            let panel = panel
                .relative()
                .min_w_0()
                .min_h_0()
                .max_w(viewport.width)
                .max_h(viewport.height);
            match edge {
                DrawerPlacement::Left => panel.left(shift).h_full(),
                DrawerPlacement::Right => panel.right(shift).h_full(),
                DrawerPlacement::Top => panel.top(shift).w_full(),
                DrawerPlacement::Bottom => panel.bottom(shift).w_full(),
            }
        } else {
            let offset = panel_size * shift;
            match edge {
                DrawerPlacement::Left => panel
                    .left(offset)
                    .top_0()
                    .bottom_0()
                    .w(panel_size)
                    .pr(gutter),
                DrawerPlacement::Right => panel
                    .right(offset)
                    .top_0()
                    .bottom_0()
                    .w(panel_size)
                    .pl(gutter),
                DrawerPlacement::Top => panel
                    .left_0()
                    .right_0()
                    .top(offset)
                    .h(panel_size)
                    .pb(gutter),
                DrawerPlacement::Bottom => panel
                    .left_0()
                    .right_0()
                    .bottom(offset)
                    .h(panel_size)
                    .pt(gutter),
            }
        };

        if open
            && close_on_escape
            && let Some(handler) = on_close.clone()
        {
            panel = panel.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if is_escape(event) {
                    cx.stop_propagation();
                    handler(window, cx);
                }
            });
        }

        if open
            && hide_veil
            && dismissible
            && let Some(handler) = on_close.clone()
        {
            panel = panel.on_mouse_down_out(move |event, window, cx| {
                if event.button == MouseButton::Left {
                    handler(window, cx);
                }
            });
        }

        let content = div()
            .id(ElementId::Name(format!("{id}-content").into()))
            .when(auto_size, |content| content.min_h_0().min_w_0())
            .size_full()
            .flex()
            .flex_col()
            .children(children);
        if scrollable {
            let (scroll, scrollbar) = ScrollContainerState::keyed(
                ElementId::Name(format!("{id}-scroll-handle").into()),
                window,
                cx,
            );
            let key_focus = focus.surface.clone();
            let region = scrollbar.wrap(
                content.flex_auto().min_h_0().min_w_0(),
                &scroll,
                ScrollAxes::Both,
                cx,
            );
            panel = panel
                .on_key_down(move |event, window, cx| {
                    focused_two_axis_scroll_on_key(&scroll, &key_focus, event, window, cx);
                })
                .child(region.size_full());
        } else {
            panel = panel.child(content);
        }
        panel = panel.children(resizer);

        let mut backdrop = div().size_full();
        if !hide_veil {
            let mut veil = div()
                .id(ElementId::Name(format!("{id}-backdrop").into()))
                .absolute()
                .inset_0()
                .bg(veil)
                .occlude();
            if open
                && dismissible
                && let Some(handler) = on_close
            {
                veil = veil.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    handler(window, cx);
                });
            }
            backdrop = backdrop.child(veil);
        }

        let panel = if auto_size {
            let anchor = div().absolute().flex().flex_col().max_w_full().max_h_full();
            match edge {
                DrawerPlacement::Left => anchor.left_0().top_0().bottom_0(),
                DrawerPlacement::Right => anchor.right_0().top_0().bottom_0(),
                DrawerPlacement::Top => anchor.top_0().left_0().right_0(),
                DrawerPlacement::Bottom => anchor.bottom_0().left_0().right_0(),
            }
            .child(panel)
            .into_any_element()
        } else {
            panel.into_any_element()
        };
        let backdrop = backdrop.child(panel);
        let focus = open.then_some(focus);
        if let Some(bounds) = container {
            ContainedDrawer {
                id: ElementId::Name(id.into()),
                bounds,
                hidden: !visible,
                focus,
                surface: Some(
                    backdrop
                        .w(bounds.size.width)
                        .h(bounds.size.height)
                        .into_any_element(),
                ),
            }
            .into_any_element()
        } else {
            window_layer(id, layer::DRAWER, focus, backdrop)
                .hide(!visible)
                .into_any_element()
        }
    }
}

struct ContainedDrawer {
    id: ElementId,
    bounds: Bounds<Pixels>,
    hidden: bool,
    focus: Option<OverlayScope>,
    surface: Option<AnyElement>,
}

impl Element for ContainedDrawer {
    type RequestLayoutState = LayoutId;
    type PrepaintState = Option<InlineLayer>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let layout = with_hidden_overlay(self.hidden, || {
            self.surface.as_mut().unwrap().request_layout(window, cx)
        });
        (window.request_layout(Style::default(), [], cx), layout)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        layout: &mut LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        if self.hidden {
            return None;
        }
        window.compute_layout(*layout, self.bounds.size.into(), cx);
        let focus = self.focus.take().map(|scope| LayerFocus {
            handle: scope.surface,
            guards: scope.guards,
            tab_order: None,
        });
        let bounds = self.bounds;
        let offset = bounds.origin - window.layout_bounds(*layout).origin + window.element_offset();
        let surface = self.surface.take().unwrap();
        Some(
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                InlineLayer::prepaint(surface, bounds, offset, focus, window, cx)
            }),
        )
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut LayoutId,
        layer: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(layer) = layer {
            window.with_content_mask(
                Some(ContentMask {
                    bounds: self.bounds,
                }),
                |window| {
                    layer.paint(window, cx);
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn fixed_drawers_fit_the_window_and_recover_their_size(cx: &mut gpui::TestAppContext) {
        struct Page(DrawerPlacement);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Drawer::new("fixed")
                    .open(true)
                    .placement(self.0)
                    .disable_transition(true)
                    .size(px(400.))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .debug_selector(|| "fixed-panel".into()),
                    )
            }
        }
        cx.update(crate::init);
        for placement in [
            DrawerPlacement::Left,
            DrawerPlacement::Right,
            DrawerPlacement::Top,
            DrawerPlacement::Bottom,
        ] {
            let (_, cx) = cx.add_window_view(|_, _| Page(placement));
            for (width, height) in [(640., 500.), (320., 240.), (640., 500.)] {
                cx.simulate_resize(gpui::size(px(width), px(height)));
                cx.run_until_parked();
                let panel = cx.debug_bounds("fixed-panel").unwrap();
                assert!(
                    panel.left() >= px(0.)
                        && panel.top() >= px(0.)
                        && panel.right() <= px(width)
                        && panel.bottom() <= px(height),
                    "{panel:?}"
                );
                let extent = if placement.is_horizontal() {
                    panel.size.width
                } else {
                    panel.size.height
                };
                assert_eq!(
                    extent,
                    px(if placement.is_horizontal() {
                        width
                    } else {
                        height
                    })
                    .min(px(400.))
                );
            }
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn drawer_dialog_name_and_focus_return(cx: &mut gpui::TestAppContext) {
        struct Page {
            launcher: FocusHandle,
            target: FocusHandle,
            policy: Option<bool>,
            open: bool,
        }
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let page = cx.entity();
                let drawer = Drawer::new("settings")
                    .accessibility_label("Account settings")
                    .open(self.open)
                    .keep_mounted(true)
                    .disable_transition(true)
                    .trap_focus(self.policy != Some(false))
                    .on_close(move |_, cx| {
                        page.update(cx, |page, cx| {
                            page.open = false;
                            cx.notify();
                        })
                    });
                let drawer = match self.policy {
                    None => drawer.return_focus(self.target.clone()),
                    Some(enabled) => drawer.restore_focus(enabled),
                };
                div()
                    .child(div().track_focus(&self.launcher))
                    .child(div().track_focus(&self.target))
                    .child(drawer.child(div().child("Settings")))
            }
        }
        cx.update(crate::init);
        let (page, cx) = cx.add_window_view(|_, cx| Page {
            launcher: cx.focus_handle(),
            target: cx.focus_handle(),
            policy: None,
            open: false,
        });
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        for policy in [None, Some(true), Some(false)] {
            cx.update(|window, cx| {
                page.update(cx, |page, cx| {
                    window.focus(&page.launcher, cx);
                    page.policy = policy;
                    page.open = true;
                    cx.notify();
                })
            });
            cx.run_until_parked();
            let tree = cx
                .update(|window, _| window.debug_a11y_tree_json())
                .unwrap();
            assert!(tree.contains(r#""role": "Dialog""#));
            assert!(tree.contains(r#""label": "Account settings""#));
            cx.simulate_keystrokes("escape");
            cx.run_until_parked();
            cx.update(|window, cx| {
                let page = page.read(cx);
                assert!(!page.open);
                assert!(
                    !window
                        .debug_a11y_tree_json()
                        .unwrap()
                        .contains(r#""role": "Dialog""#)
                );
                match policy {
                    None => assert!(page.target.is_focused(window)),
                    Some(true) => assert!(page.launcher.is_focused(window)),
                    Some(false) => assert!(window.focused(cx).is_none()),
                }
            });
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn drawer_resize_tracks_the_physical_edge(cx: &mut gpui::TestAppContext) {
        use DrawerPlacement::*;
        use gpui::point;
        struct Page(Direction, DrawerPlacement);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                crate::ThemeProvider::mode(crate::ThemeMode::Light)
                    .direction(self.0)
                    .child(
                        Drawer::new("resize")
                            .open(true)
                            .placement(self.1)
                            .resizable(true)
                            .disable_transition(true)
                            .child(div().size_full().debug_selector(|| "drawer-content".into())),
                    )
            }
        }
        cx.update(crate::init);
        for direction in [Direction::Ltr, Direction::Rtl] {
            for placement in [Left, Right, Top, Bottom] {
                let (_, cx) = cx.add_window_view(|_, _| Page(direction, placement));
                cx.simulate_resize(gpui::size(px(700.), px(600.)));
                cx.run_until_parked();
                let edge = placement.physical_edge(direction);
                let (x, y, dx, dy) = match edge {
                    Left => (404., 100., 40., 0.),
                    Right => (296., 100., -40., 0.),
                    Top => (100., 404., 0., 40.),
                    Bottom => (100., 196., 0., -40.),
                };
                let start = point(px(x), px(y));
                let end = start + point(px(dx), px(dy));
                cx.simulate_mouse_down(start, MouseButton::Left, Default::default());
                cx.simulate_mouse_move(end, MouseButton::Left, Default::default());
                cx.run_until_parked();
                let bounds = cx.debug_bounds("drawer-content").unwrap();
                assert_eq!(
                    edge.coordinate(bounds.bottom_right() - bounds.origin),
                    px(440.),
                    "{direction:?} {placement:?}"
                );
                cx.simulate_mouse_up(end, MouseButton::Left, Default::default());
                cx.simulate_mouse_move(start, None, Default::default());
                cx.run_until_parked();
                assert_eq!(cx.debug_bounds("drawer-content"), Some(bounds));

                cx.simulate_resize(gpui::size(px(320.), px(320.)));
                cx.run_until_parked();
                let rail = match edge {
                    Left => point(px(316.), px(100.)),
                    Right => point(px(4.), px(100.)),
                    Top => point(px(100.), px(316.)),
                    Bottom => point(px(100.), px(4.)),
                };
                let inward = rail - point(px(dx), px(dy));
                cx.simulate_mouse_down(rail, MouseButton::Left, Default::default());
                cx.simulate_mouse_move(inward, MouseButton::Left, Default::default());
                cx.simulate_mouse_up(inward, MouseButton::Left, Default::default());
                cx.run_until_parked();
                let narrowed = cx.debug_bounds("drawer-content").unwrap();
                assert_eq!(
                    edge.coordinate(narrowed.bottom_right() - narrowed.origin),
                    px(272.),
                    "{direction:?} {placement:?}"
                );
            }
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn drawer_auto_size_fits_content_at_each_edge(cx: &mut gpui::TestAppContext) {
        struct Page(DrawerPlacement, bool);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Drawer::new("auto")
                        .open(true)
                        .placement(self.0)
                        .scrollable(matches!(
                            self.0,
                            DrawerPlacement::Right | DrawerPlacement::Bottom
                        ))
                        .auto_size()
                        .resizable(self.1)
                        .child(div().flex_none().w(px(172.)).h(px(97.)))
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .debug_selector(|| "extent".into()),
                        ),
                )
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Full));
        use DrawerPlacement::*;
        for edge in [Left, Right, Top, Bottom] {
            let (page, cx) = cx.add_window_view(|_, _| Page(edge, false));
            cx.simulate_resize(gpui::size(px(600.), px(480.)));
            cx.run_until_parked();
            let frame = |cx: &mut gpui::VisualTestContext, ms| {
                cx.executor().advance_clock(Duration::from_millis(ms));
                cx.update(|window, cx| window.simulate_next_frame(cx));
                cx.run_until_parked();
            };
            frame(cx, 0);
            frame(cx, 100);
            let entering = cx.debug_bounds("extent").unwrap();
            frame(cx, 210);
            let bounds = cx.debug_bounds("extent").unwrap();
            let distance = edge.resize_delta(
                edge.coordinate(entering.origin),
                edge.coordinate(bounds.origin),
            );
            assert!(
                distance > px(0.)
                    && distance < edge.coordinate(bounds.bottom_right() - bounds.origin),
                "{edge:?} {entering:?}"
            );
            let (x, y, w, h) = match edge {
                Left => (0., 0., 172., 480.),
                Right => (428., 0., 172., 480.),
                Top => (0., 0., 600., 97.),
                Bottom => (0., 383., 600., 97.),
            };
            assert_eq!(
                bounds,
                Bounds::new(gpui::point(px(x), px(y)), gpui::size(px(w), px(h))),
                "{edge:?}"
            );
            cx.simulate_resize(gpui::size(px(144.), px(80.)));
            cx.run_until_parked();
            let small = cx.debug_bounds("extent").unwrap();
            assert_eq!(small.size, gpui::size(px(144.), px(80.)), "{edge:?}");
            cx.simulate_resize(gpui::size(px(600.), px(480.)));
            cx.run_until_parked();
            assert_eq!(cx.debug_bounds("extent").unwrap(), bounds);
            cx.update(|_, cx| {
                page.update(cx, |page, cx| {
                    page.1 = true;
                    cx.notify();
                })
            });
            cx.run_until_parked();
            let resizable = cx.debug_bounds("extent").unwrap();
            assert_eq!(
                edge.coordinate(resizable.bottom_right() - resizable.origin),
                DRAWER_DEFAULT_SIZE
            );
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn drawer_motion_follows_the_physical_edge_and_respects_reduced_motion(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Page(bool, Direction, DrawerPlacement);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                crate::ThemeProvider::mode(crate::ThemeMode::Light)
                    .direction(self.1)
                    .child(
                        Drawer::new("animated")
                            .open(self.0)
                            .placement(self.2)
                            .size(px(240.))
                            .child(div().size_full().debug_selector(|| "panel-content".into())),
                    )
            }
        }
        cx.update(crate::init);
        for preference in [
            crate::MotionPreference::Full,
            crate::MotionPreference::Reduced,
        ] {
            cx.update(|cx| crate::set_motion_preference(cx, preference));
            for direction in [Direction::Ltr, Direction::Rtl] {
                for placement in [
                    DrawerPlacement::Left,
                    DrawerPlacement::Right,
                    DrawerPlacement::Top,
                    DrawerPlacement::Bottom,
                ] {
                    let edge = placement.physical_edge(direction);
                    let (page, cx) = cx.add_window_view(|_, _| Page(true, direction, placement));
                    cx.simulate_resize(gpui::size(px(720.), px(540.)));
                    cx.run_until_parked();
                    let frame = |cx: &mut gpui::VisualTestContext, ms| {
                        cx.executor().advance_clock(Duration::from_millis(ms));
                        cx.update(|window, cx| window.simulate_next_frame(cx));
                        cx.run_until_parked();
                    };
                    frame(cx, 0);
                    frame(cx, 100);
                    let entering = cx.debug_bounds("panel-content").unwrap().origin;
                    frame(cx, 210);
                    let settled = cx.debug_bounds("panel-content").unwrap().origin;
                    let expected = match edge {
                        DrawerPlacement::Left | DrawerPlacement::Top => gpui::point(px(0.), px(0.)),
                        DrawerPlacement::Right => gpui::point(px(480.), px(0.)),
                        DrawerPlacement::Bottom => gpui::point(px(0.), px(300.)),
                    };
                    assert_eq!(settled, expected);
                    cx.update(|_, cx| {
                        page.update(cx, |page, cx| {
                            page.0 = false;
                            cx.notify();
                        })
                    });
                    cx.run_until_parked();
                    frame(cx, 100);
                    let leaving = cx.debug_bounds("panel-content").unwrap().origin;
                    for origin in [entering, leaving] {
                        let x =
                            edge.resize_delta(edge.coordinate(settled), edge.coordinate(origin));
                        if preference == crate::MotionPreference::Reduced {
                            assert_eq!(x, px(0.));
                        } else {
                            assert!(
                                x > px(-240.) && x < px(0.),
                                "{direction:?} {placement:?} {x:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn drawer_scrolls_both_axes_without_reserving_gutters(cx: &mut gpui::TestAppContext) {
        struct Example;
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Drawer::new("drawer")
                        .open(true)
                        .disable_transition(true)
                        .size(px(300.))
                        .scrollable(true)
                        .child(
                            div()
                                .debug_selector(|| "drawer-body".into())
                                .flex_none()
                                .w(px(640.))
                                .h(px(900.)),
                        ),
                )
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Example);
        cx.simulate_resize(gpui::size(px(600.), px(400.)));
        cx.run_until_parked();
        let swipe = |cx: &mut gpui::VisualTestContext, x, y| {
            cx.simulate_event(gpui::ScrollEvent {
                position: gpui::point(px(120.), px(120.)),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(x), px(y))),
                touch_phase: gpui::TouchPhase::Started,
                ..Default::default()
            });
            cx.run_until_parked();
            cx.debug_bounds("drawer-body").unwrap()
        };
        let moved = swipe(cx, -24., -48.);
        assert_eq!(moved.origin, gpui::point(px(-24.), px(-48.)));
        let end = swipe(cx, -1000., -1000.);
        assert_eq!(end.right(), px(300.));
        assert_eq!(end.bottom(), px(400.));
    }

    #[test]
    fn placement_names_and_defaults() {
        assert_eq!(DrawerPlacement::default(), DrawerPlacement::Left);
        assert_eq!(DrawerPlacement::Left.name(), "left");
        assert_eq!(DrawerPlacement::Right.name(), "right");
        assert_eq!(DrawerPlacement::Top.name(), "top");
        assert_eq!(DrawerPlacement::Bottom.name(), "bottom");
        assert_eq!(DRAWER_DEFAULT_SIZE, px(400.0));
    }

    #[test]
    fn resize_delta_follows_the_placement_sign() {
        let start = px(300.0);
        let end = px(340.0);
        assert_eq!(DrawerPlacement::Left.resize_delta(start, end), px(40.0));
        assert_eq!(DrawerPlacement::Top.resize_delta(start, end), px(40.0));
        assert_eq!(DrawerPlacement::Right.resize_delta(end, start), px(40.0));
        assert_eq!(DrawerPlacement::Bottom.resize_delta(end, start), px(40.0));
    }

    #[test]
    fn only_horizontal_edges_mirror_in_rtl() {
        assert_eq!(
            DrawerPlacement::Left.physical_edge(Direction::Rtl),
            DrawerPlacement::Right
        );
        assert_eq!(
            DrawerPlacement::Right.physical_edge(Direction::Rtl),
            DrawerPlacement::Left
        );
        assert_eq!(
            DrawerPlacement::Top.physical_edge(Direction::Rtl),
            DrawerPlacement::Top
        );
        assert_eq!(
            DrawerPlacement::Bottom.physical_edge(Direction::Rtl),
            DrawerPlacement::Bottom
        );
        assert_eq!(
            DrawerPlacement::Left.physical_edge(Direction::Ltr),
            DrawerPlacement::Left
        );
    }
}
