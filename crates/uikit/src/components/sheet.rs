//! Gravity [`Sheet`] — a mobile-style bottom sheet adapted to desktop.
//!
//! Ports the visual language of `@gravity-ui/uikit` v8.3.0 `Sheet/` (`Sheet.scss`,
//! `SheetContentArea`, `SheetVeil`): a bottom-anchored panel over a veiled backdrop, 20px top
//! corner radius, a 20px top bar with a 40×4 `line-generic` drag handle, a centered `body-2`
//! title and scrollable content with 10px side padding.
//!
//! The desktop sheet slides over a veil and takes focus while open. Users can dismiss it
//! with Escape, a backdrop click, or by dragging down from the top handle.
//!
//! # Public API
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Sheet, Text};
//! # fn build() -> impl gpui::IntoElement {
//! Sheet::new("filters")
//!     .open(true)
//!     .title("Filters")
//!     .on_close(|_window, _cx| { /* set open = false and re-render */ })
//!     .child(Text::new("Sheet content"))
//! # }
//! ```
//!
//! # Deviations from the web component
//!
//! * The URL hash integration is web-only.
//! * `container`/`disablePortal` have no GPUI equivalent (always a deferred window layer).
//! * The sheet is always the full window width, like the web `width: 100%`; [`Sheet::max_width`]
//!   is a desktop extension for apps that want a narrower panel (the Gravity web Sheet has no
//!   max-width prop).

use std::{cell::Cell, fmt, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, DispatchPhase, Element, ElementId, Entity, FocusHandle,
    GlobalElementId, InspectorElementId, IntoElement, KeyDownEvent, LayoutId, MouseButton,
    MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, ScrollDelta,
    ScrollEvent, SharedString, TouchPhase, Window, canvas, div, point, prelude::*, px,
};

use crate::components::overlay::{
    OverlayFocusOptions, OverlayFocusReturn, OverlayTransition, TransitionHandler, is_escape,
    layer, overlay_is_hidden, prefers_reduced_motion, sync_overlay_focus, window_layer,
};
use crate::components::scroll_container::{ScrollAxes, ScrollContainerState};
use crate::components::scrollbar::focused_scroll_panel_on_key;
use crate::styling::h_flex;
use crate::theme::ActiveTheme;
use crate::typography::{Text, TextColor, TextVariant};

#[path = "sheet_motion.rs"]
mod motion;

use motion::SheetMotion;

/// Default coefficient limiting the sheet height to 90% of the window height.
pub const SHEET_MAX_HEIGHT_COEFFICIENT: f32 = 0.9;
/// Height of the sheet's top bar.
pub const SHEET_TOP_BAR_HEIGHT: Pixels = px(20.0);
/// The Gravity sheet top corner radius.
pub const SHEET_TOP_RADIUS: Pixels = px(20.0);

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A bottom sheet panel.
#[derive(IntoElement)]
pub struct Sheet {
    id: String,
    open: bool,
    keep_mounted: bool,
    on_close: Option<CloseHandler>,
    title: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    content_padding: Pixels,
    max_height_coefficient: f32,
    max_width: Option<Pixels>,
    hide_top_bar: bool,
    always_full_height: bool,
    drag_to_close: bool,
    allow_hide_on_content_scroll: bool,
    disable_transition: bool,
    on_transition: Option<TransitionHandler>,
    dismissible: bool,
    close_on_escape: bool,
    initial_focus: Option<FocusHandle>,
    return_focus: OverlayFocusReturn,
    children: Vec<AnyElement>,
}

impl fmt::Debug for Sheet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sheet")
            .field("id", &self.id)
            .field("open", &self.open)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl Sheet {
    /// A sheet with the given `id` (used for element and focus state ids).
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            open: false,
            keep_mounted: false,
            on_close: None,
            title: None,
            accessibility_label: None,
            content_padding: px(10.0),
            max_height_coefficient: SHEET_MAX_HEIGHT_COEFFICIENT,
            max_width: None,
            hide_top_bar: false,
            always_full_height: false,
            drag_to_close: true,
            allow_hide_on_content_scroll: false,
            disable_transition: false,
            on_transition: None,
            dismissible: true,
            close_on_escape: true,
            initial_focus: None,
            return_focus: OverlayFocusReturn::Previous,
            children: Vec::new(),
        }
    }

    /// Controlled visibility (Gravity `open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    /// Called when the sheet wants to close (Escape or a backdrop click). The sheet does not
    /// close itself — update [`Sheet::open`] and re-render.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// The centered title shown under the top bar (Gravity `title`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the horizontal content inset (Gravity's `--g-sheet-content-padding`).
    pub fn content_padding(mut self, padding: Pixels) -> Self {
        self.content_padding = padding.max(Pixels::ZERO);
        self
    }

    /// Limits the sheet height to this fraction of the window height (Gravity
    /// `maxContentHeightCoefficient`, range `0.0..=1.0`, default `0.9`).
    pub fn max_height_coefficient(mut self, coefficient: f32) -> Self {
        self.max_height_coefficient = coefficient.clamp(0.0, 1.0);
        self
    }

    /// An optional maximum panel width; the panel stays centered when set (desktop adaptation).
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = Some(max_width.into());
        self
    }

    /// Hide the top bar and its drag handle (Gravity `hideTopBar`).
    pub fn hide_top_bar(mut self, hide_top_bar: bool) -> Self {
        self.hide_top_bar = hide_top_bar;
        self
    }

    /// Fills the available height even when the content is short (Gravity `alwaysFullHeight`).
    pub fn always_full_height(mut self, full: bool) -> Self {
        self.always_full_height = full;
        self
    }

    /// Enables or disables mouse drag-to-close from the top bar.
    pub fn drag_to_close(mut self, drag: bool) -> Self {
        self.drag_to_close = drag;
        self
    }

    pub fn allow_hide_on_content_scroll(mut self, enabled: bool) -> Self {
        self.allow_hide_on_content_scroll = enabled;
        self
    }

    /// Skips the slide and veil transitions.
    pub fn disable_transition(mut self, disabled: bool) -> Self {
        self.disable_transition = disabled;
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

    /// Whether a click on the veil closes the sheet (Gravity `disableOutsideClick`, inverted).
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Whether Escape closes the sheet (Gravity `disableEscapeKeyDown`, inverted).
    pub fn close_on_escape(mut self, close_on_escape: bool) -> Self {
        self.close_on_escape = close_on_escape;
        self
    }

    /// Focuses a control in the sheet when it opens.
    pub fn initial_focus(mut self, handle: FocusHandle) -> Self {
        self.initial_focus = Some(handle);
        self
    }

    /// Restores focus to this control when the sheet closes.
    pub fn return_focus(mut self, handle: FocusHandle) -> Self {
        self.return_focus = OverlayFocusReturn::Target(handle);
        self
    }

    /// Set to `false` to skip focus restoration on close (Gravity `returnFocus={false}`).
    pub fn restore_focus(mut self, enabled: bool) -> Self {
        self.return_focus = OverlayFocusReturn::restore_previous(enabled);
        self
    }
}

impl ParentElement for Sheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            keep_mounted,
            on_close,
            title,
            accessibility_label,
            content_padding,
            max_height_coefficient,
            max_width,
            hide_top_bar,
            always_full_height,
            drag_to_close,
            allow_hide_on_content_scroll,
            disable_transition,
            on_transition,
            dismissible,
            close_on_escape,
            initial_focus,
            return_focus,
            children,
        } = self;

        let hidden_by_ancestor = overlay_is_hidden();
        let keep_mounted = keep_mounted || (hidden_by_ancestor && open);
        let open = open && !hidden_by_ancestor;
        let focus = sync_overlay_focus(
            ElementId::Name(format!("{id}-focus").into()),
            open,
            OverlayFocusOptions {
                trap: true,
                initial: initial_focus,
                return_to: return_focus,
            },
            window,
            cx,
        );

        let state = window.use_keyed_state(
            ElementId::Name(format!("{id}-motion").into()),
            cx,
            |_, _| SheetMotion::default(),
        );
        let animate = !hidden_by_ancestor && !disable_transition;
        let reduced_motion = prefers_reduced_motion(cx);
        let now = cx.background_executor().now();
        let drag_enabled = !hide_top_bar && drag_to_close && on_close.is_some();
        let (frame, offset, moving, veil_opacity) = state.update(cx, |state, _| {
            let enabled = if state.content_drag.is_some() {
                allow_hide_on_content_scroll && on_close.is_some()
            } else {
                drag_enabled
            };
            if !enabled && state.dragging() {
                state.cancel_drag(now);
            }
            let (frame, offset, moving) = state.frame(open, animate, now);
            let veil_opacity = state.veil_opacity(frame.progress, offset);
            (
                frame,
                state.panel_offset(offset, reduced_motion),
                moving,
                veil_opacity,
            )
        });
        let reveal = frame.progress;
        frame.notify(on_transition, window, cx);
        if moving {
            window.request_animation_frame();
        }
        let visible = open || reveal > 0.0;
        if !visible && !keep_mounted {
            return div().into_any_element();
        }

        let (scroll, scrollbar) = ScrollContainerState::keyed(
            ElementId::Name(format!("{id}-scroll-handle").into()),
            window,
            cx,
        );
        let theme = cx.theme();
        let viewport = window.viewport_size();
        let max_height = viewport.height * max_height_coefficient;
        let top_height = if hide_top_bar {
            Pixels::ZERO
        } else {
            SHEET_TOP_BAR_HEIGHT.min(max_height)
        };
        let content_height = (max_height - top_height).max(Pixels::ZERO);

        let mut panel = div()
            .id(ElementId::Name(format!("{id}-panel").into()))
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .mx_auto()
            .w_full()
            .max_h(max_height)
            .when(always_full_height, |panel| panel.h(max_height))
            .flex()
            .flex_col()
            .overflow_hidden()
            .when(!hide_top_bar, |panel| panel.rounded_t(SHEET_TOP_RADIUS))
            .bg(theme.color.base_float)
            .when(reduced_motion, |panel| panel.opacity(veil_opacity))
            .occlude()
            .when(open, |panel| {
                panel
                    .track_focus(&focus.surface)
                    .role(gpui::Role::Dialog)
                    .when_some(
                        accessibility_label.or_else(|| title.clone()),
                        |panel, label| panel.aria_label(label),
                    )
                    .a11y_synthetic_children(|tree| tree.parent_node().set_modal())
            })
            .when(!open, |panel| {
                panel
                    .capture_any_mouse_down(|_, _, cx| cx.stop_propagation())
                    .capture_any_mouse_up(|_, _, cx| cx.stop_propagation())
            });
        if let Some(max_width) = max_width {
            panel = panel.max_w(max_width);
        }

        if open {
            let dismiss = on_close.clone();
            let scroll = scroll.clone();
            let key_focus = focus.surface.clone();
            panel = panel.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if close_on_escape
                    && is_escape(event)
                    && let Some(handler) = &dismiss
                {
                    cx.stop_propagation();
                    handler(window, cx);
                    return;
                }
                if !window.default_prevented() {
                    focused_scroll_panel_on_key(&scroll, &key_focus, event, window, cx);
                }
            });
        }

        if !hide_top_bar {
            let mut bar = div()
                .id(ElementId::Name(format!("{id}-handle").into()))
                .h(top_height)
                .w_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(40.0))
                        .h(px(4.0))
                        .rounded(px(4.0))
                        .bg(theme.color.line_generic),
                );
            if open
                && drag_to_close
                && let Some(handler) = on_close.clone()
            {
                let drag_state = state.clone();
                bar = bar
                    .cursor_grab()
                    .active(|style| style.cursor_grabbing())
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        drag_state.update(cx, |state, cx| {
                            state.begin_drag(
                                event.position.y,
                                cx.background_executor().now(),
                                animate,
                            );
                            cx.notify();
                        });
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .child(drag_events(state.clone(), handler));
            }
            panel = panel.child(bar);
        }

        let mut content = div()
            .id(ElementId::Name(format!("{id}-content").into()))
            .w_full()
            .max_h(content_height)
            .flex()
            .flex_col()
            .flex_shrink(1.0)
            .px(content_padding);

        if let Some(title) = title {
            content = content.child(
                div()
                    .w_full()
                    .pb(px(8.0))
                    .text_align(gpui::TextAlign::Center)
                    .child(
                        // Gravity title line-height is 28px (`.g-sheet-content-area__content-title`).
                        h_flex().h(px(28.0)).w_full().justify_center().child(
                            Text::new(title)
                                .variant(TextVariant::Body2)
                                .color(TextColor::Primary)
                                .ellipsis(),
                        ),
                    ),
            );
        }
        let swipe_state = state.clone();
        let first_move = if open
            && allow_hide_on_content_scroll
            && let Some(handler) = on_close.clone()
        {
            let first = Rc::new(Cell::new(false));
            panel = panel.child(content_drag_events(state.clone(), handler, first.clone()));
            Some(first)
        } else {
            state.read(cx).awaiting_direction.set(false);
            None
        };
        panel = panel.child(
            scrollbar
                .wrap(
                    content.children(children),
                    &scroll,
                    ScrollAxes::Vertical,
                    cx,
                )
                .flex_auto()
                .w_full()
                .on_scroll(move |event, window, cx| {
                    if first_move.as_ref().is_some_and(|first| first.take())
                        && !event.modifiers.modified()
                        && let ScrollDelta::Pixels(delta) = event.delta
                        && scroll.offset().y == Pixels::ZERO
                        && !swipe_state.read(cx).dragging()
                    {
                        if delta.x == Pixels::ZERO && delta.y == Pixels::ZERO {
                            swipe_state.read(cx).awaiting_direction.set(true);
                        } else if delta.y > delta.x.abs() {
                            swipe_state.update(cx, |motion, cx| {
                                let now = cx.background_executor().now();
                                motion.begin_drag(Pixels::ZERO, now, animate);
                                motion.content_drag = Some(delta.y);
                                motion.drag_to(point(Pixels::ZERO, delta.y), now);
                                cx.notify();
                            });
                        }
                    }
                    if event.delta.pixel_delta(window.line_height()).y != Pixels::ZERO {
                        cx.stop_propagation();
                    }
                }),
        );

        let mut veil = div()
            .id(ElementId::Name(format!("{id}-backdrop").into()))
            .absolute()
            .inset_0()
            .occlude()
            .bg(theme.color.sfx_veil)
            .opacity(veil_opacity);
        if open
            && !moving
            && dismissible
            && let Some(handler) = on_close
        {
            veil = veil.on_click(move |_, window, cx| {
                cx.stop_propagation();
                handler(window, cx);
            });
        }

        let backdrop = div()
            .size_full()
            .overflow_hidden()
            .child(veil)
            .child(SheetSlide {
                panel: panel.into_any_element(),
                state,
                reveal: if reduced_motion { 1.0 } else { reveal },
                offset,
            });
        window_layer(id, layer::SHEET, open.then_some(focus), backdrop)
            .hide(!visible)
            .into_any_element()
    }
}

fn content_drag_events(
    state: Entity<SheetMotion>,
    on_close: CloseHandler,
    first: Rc<Cell<bool>>,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let pending = state.read(cx).awaiting_direction.take();
                first.set(
                    event.touch_phase == TouchPhase::Started
                        || (pending && event.touch_phase == TouchPhase::Moved),
                );
                let Some(distance) = state.read(cx).content_drag else {
                    return;
                };
                let close = state.update(cx, |motion, cx| {
                    let now = cx.background_executor().now();
                    cx.notify();
                    match (event.touch_phase, event.delta) {
                        (TouchPhase::Ended, _) => motion.end_drag(now),
                        (TouchPhase::Moved, ScrollDelta::Pixels(delta)) => {
                            let y = (distance + delta.y).max(Pixels::ZERO);
                            motion.content_drag = Some(y);
                            motion.drag_to(point(Pixels::ZERO, y), now);
                            false
                        }
                        _ => {
                            motion.cancel_drag(now);
                            false
                        }
                    }
                });
                if event.touch_phase != TouchPhase::Started {
                    cx.stop_propagation();
                }
                if close {
                    on_close(window, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

fn drag_events(state: Entity<SheetMotion>, on_close: CloseHandler) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let moving = state.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture
                    || moving.read(cx).content_drag.is_some()
                    || !moving.read(cx).dragging()
                {
                    return;
                }
                moving.update(cx, |motion, cx| {
                    if event.dragging() {
                        motion.drag_to(event.position, cx.background_executor().now());
                    } else {
                        motion.cancel_drag(cx.background_executor().now());
                    }
                    cx.notify();
                });
                cx.stop_propagation();
            });
            let released = state.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture
                    || event.button != MouseButton::Left
                    || released.read(cx).content_drag.is_some()
                    || !released.read(cx).dragging()
                {
                    return;
                }
                let close = released.update(cx, |motion, cx| {
                    let close = motion.end_drag(cx.background_executor().now());
                    cx.notify();
                    close
                });
                cx.stop_propagation();
                if close {
                    on_close(window, cx);
                }
            });
            window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture
                    && state.read(cx).content_drag.is_none()
                    && state.read(cx).dragging()
                {
                    state.update(cx, |motion, cx| {
                        motion.cancel_drag(cx.background_executor().now());
                        cx.notify();
                    });
                }
            });
        },
    )
    .absolute()
    .size_0()
}

struct SheetSlide {
    panel: AnyElement,
    state: Entity<SheetMotion>,
    reveal: f32,
    offset: Pixels,
}

impl Element for SheetSlide {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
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
    ) -> (LayoutId, ()) {
        (self.panel.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.state.read(cx).height.set(bounds.size.height);
        let distance = bounds.size.height * (1.0 - self.reveal) + self.offset * self.reveal;
        self.panel.prepaint_at(
            window.element_offset() + point(Pixels::ZERO, distance),
            window,
            cx,
        );
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.panel.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn stacked_sheets_restore_each_launcher_and_expose_dialog_names(cx: &mut gpui::TestAppContext) {
        struct Page {
            depth: usize,
            launcher: FocusHandle,
            more: FocusHandle,
        }
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let close = |level| {
                    let page = cx.weak_entity();
                    move |_: &mut Window, cx: &mut App| {
                        let _ = page.update(cx, |page, cx| {
                            page.depth = level;
                            cx.notify();
                        });
                    }
                };
                div()
                    .size_full()
                    .child(
                        crate::Button::new("launch")
                            .label("Open")
                            .with_focus_handle(self.launcher.clone()),
                    )
                    .child(
                        Sheet::new("first")
                            .open(self.depth >= 1)
                            .disable_transition(true)
                            .title("Filters")
                            .initial_focus(self.more.clone())
                            .return_focus(self.launcher.clone())
                            .on_close(close(0))
                            .child(
                                crate::Button::new("more")
                                    .label("More")
                                    .with_focus_handle(self.more.clone()),
                            ),
                    )
                    .child(
                        Sheet::new("second")
                            .open(self.depth == 2)
                            .keep_mounted(true)
                            .disable_transition(true)
                            .title("Options")
                            .accessibility_label("Advanced filters")
                            .return_focus(self.more.clone())
                            .on_close(close(1)),
                    )
            }
        }
        cx.update(crate::init);
        let (page, cx) = cx.add_window_view(|_, cx| Page {
            depth: 1,
            launcher: cx.focus_handle(),
            more: cx.focus_handle(),
        });
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        cx.update(|window, cx| {
            page.update(cx, |page, cx| {
                assert!(page.more.is_focused(window));
                page.depth = 2;
                cx.notify();
            })
        });
        for depth in [2, 1, 0] {
            if depth < 2 {
                cx.simulate_keystrokes("escape");
            }
            cx.run_until_parked();
            cx.update(|window, cx| {
                let page = page.read(cx);
                assert_eq!(page.depth, depth);
                assert_eq!(page.more.is_focused(window), depth == 1);
                assert_eq!(page.launcher.is_focused(window), depth == 0);
                let tree = window.debug_a11y_tree_json().unwrap();
                assert_eq!(tree.matches(r#""role": "Dialog""#).count(), depth, "{tree}");
                assert_eq!(tree.contains(r#""label": "Filters""#), depth >= 1, "{tree}");
                assert_eq!(
                    tree.contains(r#""label": "Advanced filters""#),
                    depth == 2,
                    "{tree}"
                );
            });
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn sheet_content_swipe_only_dismisses_when_started_at_the_top(cx: &mut gpui::TestAppContext) {
        use gpui::TouchPhase::{Cancelled, Ended, Moved, Started};
        use std::cell::Cell;

        struct Page(bool, Rc<Cell<usize>>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let closes = self.1.clone();
                div().size_full().child(
                    Sheet::new("swipe")
                        .open(true)
                        .disable_transition(true)
                        .allow_hide_on_content_scroll(self.0)
                        .on_close(move |_, _| closes.set(closes.get() + 1))
                        .child(
                            div()
                                .debug_selector(|| "swipe-body".into())
                                .flex_none()
                                .w_full()
                                .h(px(800.)),
                        ),
                )
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Full));
        for enabled in [false, true] {
            let closes = Rc::new(Cell::new(0));
            let (_, cx) = cx.add_window_view(|_, _| Page(enabled, closes.clone()));
            cx.simulate_resize(gpui::size(px(360.), px(400.)));
            cx.run_until_parked();
            let top = cx.debug_bounds("swipe-body").unwrap().top();
            let mut swipe = |touch_phase, y: f32| {
                cx.simulate_event(gpui::ScrollEvent {
                    position: point(px(120.), px(220.)),
                    delta: gpui::ScrollDelta::Pixels(point(px(0.), px(y))),
                    touch_phase,
                    ..Default::default()
                });
                cx.run_until_parked();
                cx.debug_bounds("swipe-body").unwrap().top()
            };
            assert_eq!(swipe(Started, -42.), top - px(42.));
            swipe(Ended, 0.);
            assert_eq!(swipe(Started, 42.), top);
            assert_eq!(swipe(Moved, 65.), top);
            swipe(Ended, 0.);
            assert_eq!(closes.get(), 0);

            let pulled = if enabled { top + px(65.) } else { top };
            assert_eq!(swipe(Started, 65.), pulled);
            assert_eq!(swipe(Cancelled, 0.), top);
            assert_eq!(closes.get(), 0);

            swipe(Started, 0.);
            assert_eq!(swipe(Moved, 65.), pulled);
            assert_eq!(swipe(Cancelled, 0.), top);
            swipe(Started, 20.);
            assert_eq!(swipe(Moved, 45.), pulled);
            assert_eq!(closes.get(), 0);
            swipe(Ended, 0.);
            swipe(Ended, 0.);
            assert_eq!(closes.get(), usize::from(enabled));
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn sheet_scroll_keeps_padding_and_stops_at_both_edges(cx: &mut gpui::TestAppContext) {
        struct Page(gpui::ScrollHandle);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(
                        crate::ScrollContainer::new("page")
                            .height(px(400.))
                            .with_scroll_handle(self.0.clone())
                            .child(div().flex_none().h(px(1600.))),
                    )
                    .child(
                        Sheet::new("test")
                            .open(true)
                            .disable_transition(true)
                            .content_padding(px(16.))
                            .child(
                                div()
                                    .debug_selector(|| "body".into())
                                    .flex_none()
                                    .w_full()
                                    .h(px(800.)),
                            ),
                    )
            }
        }
        cx.update(crate::init);
        let outer = gpui::ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Page(outer.clone()));
        cx.simulate_resize(gpui::size(px(360.), px(400.)));
        cx.run_until_parked();
        outer.set_offset(point(px(0.), px(-100.)));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let swipe = |cx: &mut gpui::VisualTestContext, y: f32| {
            cx.simulate_event(gpui::ScrollEvent {
                position: point(px(120.), px(220.)),
                delta: gpui::ScrollDelta::Pixels(point(px(0.), px(y))),
                touch_phase: gpui::TouchPhase::Started,
                ..Default::default()
            });
            cx.run_until_parked();
            assert_eq!(outer.offset().y, px(-100.));
            let body = cx.debug_bounds("body").unwrap();
            assert_eq!(body.left(), px(16.));
            assert_eq!(body.right(), px(344.));
            body
        };
        let top = swipe(cx, 40.);
        assert_eq!(swipe(cx, -42.).top(), top.top() - px(42.));
        let bottom = swipe(cx, -1000.);
        assert_eq!(bottom.bottom(), px(400.));
        assert_eq!(swipe(cx, -50.), bottom);
        assert_eq!(swipe(cx, 1000.), top);
    }

    #[test]
    fn sheet_tokens_match_scss() {
        assert_eq!(SHEET_TOP_BAR_HEIGHT, px(20.0));
        assert_eq!(SHEET_TOP_RADIUS, px(20.0));
        let sheet = Sheet::new("test");
        assert_eq!(sheet.max_height_coefficient, 0.9);
        assert!(!sheet.hide_top_bar);
        assert!(!sheet.keep_mounted);
    }
}
