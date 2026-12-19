//! Gravity [`Modal`] — a centered overlay dialog over a veiled backdrop.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Modal/` (`Modal.tsx` + `Modal.scss`):
//!
//! * a `position: fixed` layer filling the window with `--g-color-sfx-veil` backdrop;
//! * a centered content surface with `--g-color-base-modal` background,
//!   `border-radius: 5px` (Gravity's `$modal-default-border-radius`). Gravity paints **no**
//!   box-shadow on the modal surface (the veil provides the depth), so the port has none;
//! * `--g-modal-width/height/min-*/max-*` sizing, with a 20px window margin
//!   (`$modal-default-margin`);
//! * controlled [`Modal::open`], dismissal via [`Modal::on_close`] (Escape and, optionally, a
//!   backdrop click) and focus management: the surface takes focus after entering and the
//!   previously focused element gets it back after the modal exits.
//!
//! The layer is painted by a deferred window-level draw, so a modal rendered anywhere in the
//! element tree (even inside a scroll container) covers the whole window and is not clipped.
//!
//! # Public API
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Modal, Text};
//! # fn build() -> impl gpui::IntoElement {
//! Modal::new("confirm")
//!     .open(true)
//!     .on_close(|_window, _cx| { /* set open = false and re-render */ })
//!     .width(gpui::px(480.0))
//!     .max_height(gpui::px(560.0))
//!     .child(Text::new("Modal content"))
//! # }
//! ```
//!
//! # Deviations from the web component
//!
//! * The desktop fade is ported. GPUI has no whole-element scale transform for the opening surface.
//! * The modal traps Tab and Shift+Tab and restores focus by default when it closes.
//! * The web visually-hidden dismiss button is omitted.
//! * The `container`/`disablePortal` props have no GPUI equivalent.

use std::{
    cell::RefCell,
    fmt,
    rc::{Rc, Weak},
    time::Duration,
};

use gpui::{
    AnyElement, AnyWindowHandle, App, ElementId, FocusHandle, Global, IntoElement, KeyDownEvent,
    ParentElement, Pixels, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::components::overlay::{
    FloatingMotion, OverlayEasing, OverlayFocusOptions, OverlayFocusReturn, OverlayScope,
    OverlayTransition, TransitionHandler, is_escape, is_escape_key, layer, overlay_is_hidden,
    prefers_reduced_motion, sync_overlay_focus_when, window_layer,
};
use crate::components::scroll_container::{ScrollAxes, ScrollContainerState};
use crate::components::scrollbar::focused_two_axis_scroll_on_key;
use crate::icons::IconName;
use crate::theme::{
    ActiveTheme, DEFAULT_MODAL_BORDER_RADIUS, DEFAULT_MODAL_MARGIN, Direction, direction, is_mobile,
};

/// Gravity's default margin between the modal surface and the window edges
/// (`$modal-default-margin: 20px`).
pub const MODAL_MARGIN: Pixels = DEFAULT_MODAL_MARGIN;
/// Gravity's default modal border radius (`$modal-default-border-radius`).
pub const MODAL_BORDER_RADIUS: Pixels = DEFAULT_MODAL_BORDER_RADIUS;

const FADE_DURATION: Duration = Duration::from_millis(150);

type CloseHandler = Rc<dyn Fn(ModalCloseReason, &mut Window, &mut App) + 'static>;

#[derive(Default)]
struct ModalState {
    motion: FloatingMotion,
    visible: bool,
    engaged: bool,
    opening_escape: Option<(OverlayScope, Option<CloseHandler>)>,
}

impl ModalState {
    fn sync(&mut self, visible: bool, open: bool, moving: bool) -> bool {
        self.engaged = visible && (self.engaged || (open && !moving));
        let was_visible = std::mem::replace(&mut self.visible, visible);
        visible && !was_visible
    }
}

#[derive(Default)]
struct ModalStack(Vec<(AnyWindowHandle, Weak<RefCell<ModalState>>)>);

impl Global for ModalStack {}

impl ModalStack {
    fn push(modal: &Rc<RefCell<ModalState>>, window: &Window, cx: &mut App) {
        if !cx.has_global::<Self>() {
            cx.intercept_keystrokes(|event, window, cx| {
                if !is_escape_key(&event.keystroke) {
                    return;
                }
                let dismiss =
                    Self::top(window, cx).and_then(|modal| modal.borrow().opening_escape.clone());
                if let Some((scope, handler)) = dismiss
                    && !scope.surface.contains_focused(window, cx)
                    && !scope.area.contains_focus(window, cx)
                {
                    if let Some(handler) = handler {
                        handler(ModalCloseReason::EscapeKey, window, cx);
                    }
                    cx.stop_propagation();
                }
            })
            .detach();
        }
        let entries = &mut cx.default_global::<Self>().0;
        entries.retain(|(_, entry)| {
            entry
                .upgrade()
                .is_some_and(|entry| !Rc::ptr_eq(&entry, modal) && entry.borrow().visible)
        });
        entries.push((window.window_handle(), Rc::downgrade(modal)));
    }

    fn top(window: &Window, cx: &App) -> Option<Rc<RefCell<ModalState>>> {
        cx.try_global::<Self>()?
            .0
            .iter()
            .rev()
            .filter(|(owner, _)| *owner == window.window_handle())
            .filter_map(|(_, modal)| modal.upgrade())
            .find(|modal| modal.borrow().visible)
    }
}

/// Why an open modal asked its caller to close it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModalCloseReason {
    EscapeKey,
    OutsidePress,
    CloseButton,
}

/// A centered Gravity modal dialog.
#[derive(IntoElement)]
pub struct Modal {
    accessibility_label: Option<SharedString>,
    id: String,
    open: bool,
    on_close: Option<CloseHandler>,
    width: Option<Pixels>,
    min_width: Option<Pixels>,
    max_width: Option<Pixels>,
    height: Option<Pixels>,
    min_height: Option<Pixels>,
    max_height: Option<Pixels>,
    margin: Option<Pixels>,
    radius: Option<Pixels>,
    dismissible: bool,
    close_on_escape: bool,
    close_button: bool,
    scrollable: bool,
    mobile: Option<bool>,
    keep_mounted: bool,
    disable_transition: bool,
    on_transition: Option<TransitionHandler>,
    initial_focus: Option<FocusHandle>,
    focus_surface: bool,
    return_focus: OverlayFocusReturn,
    children: Vec<AnyElement>,
}

impl fmt::Debug for Modal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Modal")
            .field("id", &self.id)
            .field("open", &self.open)
            .field("width", &self.width)
            .field("children", &self.children.len())
            .finish_non_exhaustive()
    }
}

impl Modal {
    /// A modal with the given `id` (used for the element and focus state ids).
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            accessibility_label: None,
            open: false,
            on_close: None,
            width: None,
            min_width: None,
            max_width: None,
            height: None,
            min_height: None,
            max_height: None,
            margin: None,
            radius: None,
            dismissible: true,
            close_on_escape: true,
            close_button: false,
            scrollable: false,
            mobile: None,
            keep_mounted: false,
            disable_transition: false,
            on_transition: None,
            initial_focus: None,
            focus_surface: false,
            return_focus: OverlayFocusReturn::Previous,
            children: Vec::new(),
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Controlled visibility (Gravity `open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called when the modal wants to close (Escape, backdrop click or the close button).
    /// The modal does not close itself — update [`Modal::open`] and re-render.
    pub fn on_close(self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close_with_reason(move |_, window, cx| handler(window, cx))
    }

    /// Receives the user's dismissal reason (Gravity's `onOpenChange` reason).
    pub fn on_close_with_reason(
        mut self,
        handler: impl Fn(ModalCloseReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// The fixed content width (Gravity `--g-modal-width`).
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// The minimum content width (Gravity `--g-modal-min-width`).
    pub fn min_width(mut self, min_width: impl Into<Pixels>) -> Self {
        self.min_width = Some(min_width.into());
        self
    }

    /// The maximum content width (Gravity `--g-modal-max-width`).
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = Some(max_width.into());
        self
    }

    /// The fixed content height (Gravity `--g-modal-height`).
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// The minimum content height (Gravity `--g-modal-min-height`).
    pub fn min_height(mut self, min_height: impl Into<Pixels>) -> Self {
        self.min_height = Some(min_height.into());
        self
    }

    /// The maximum content height (Gravity `--g-modal-max-height`).
    /// A desktop panel taller than the window can scroll inside the surrounding overlay.
    pub fn max_height(mut self, max_height: impl Into<Pixels>) -> Self {
        self.max_height = Some(max_height.into());
        self
    }

    /// Override the space around the surface (Gravity `--g-modal-margin`).
    pub fn margin(mut self, margin: impl Into<Pixels>) -> Self {
        self.margin = Some(margin.into());
        self
    }

    /// Override the surface corner radius (Gravity `--g-modal-border-radius`).
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// Whether a click on the backdrop closes the modal (Gravity `disableOutsideClick`,
    /// inverted). Default `true`.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Whether Escape closes the modal (Gravity `disableEscapeKeyDown`, inverted).
    /// Default `true`.
    pub fn close_on_escape(mut self, close_on_escape: bool) -> Self {
        self.close_on_escape = close_on_escape;
        self
    }

    /// Show a flat close button in the top-right corner of the surface (extension; Gravity's
    /// bare `Modal` has none, its `Dialog` adds one).
    pub fn close_button(mut self, close_button: bool) -> Self {
        self.close_button = close_button;
        self
    }

    /// Scroll within the surface (Gravity `contentOverflow="auto"`).
    /// By default, the overlay scrolls around the full-sized surface.
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// Override the inherited mobile layout and bottom-entry transition.
    pub fn mobile(mut self, mobile: bool) -> Self {
        self.mobile = Some(mobile);
        self
    }

    pub fn keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    /// Skip entering and leaving animations (Gravity `disableTransition`).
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

    /// Override the surface focus on open (Gravity `initialFocus`).
    pub fn initial_focus(mut self, handle: FocusHandle) -> Self {
        self.initial_focus = Some(handle);
        self
    }

    pub(crate) fn focus_surface(mut self, focus_surface: bool) -> Self {
        self.focus_surface = focus_surface;
        self
    }

    /// Override the focus target on close (Gravity `returnFocus`).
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
}

impl ParentElement for Modal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            accessibility_label,
            id,
            open,
            on_close,
            width,
            min_width,
            max_width,
            height,
            min_height,
            max_height,
            margin,
            radius,
            dismissible,
            close_on_escape,
            close_button,
            scrollable,
            mobile,
            keep_mounted,
            disable_transition,
            on_transition,
            initial_focus,
            focus_surface,
            return_focus,
            children,
        } = self;

        let mobile = mobile.unwrap_or_else(|| is_mobile(cx));
        let direction = direction(cx);
        let scrollable = scrollable || mobile;
        let hidden_by_ancestor = overlay_is_hidden();
        let keep_mounted = keep_mounted || (hidden_by_ancestor && open);
        let open = open && !hidden_by_ancestor;
        let state = window
            .use_keyed_state(ElementId::Name(format!("{id}-modal").into()), cx, |_, _| {
                Rc::new(RefCell::new(ModalState::default()))
            })
            .read(cx)
            .clone();
        let animated = !hidden_by_ancestor && !disable_transition;
        let frame = state.borrow_mut().motion.update(
            open,
            animated,
            cx.background_executor().now(),
            FADE_DURATION,
            OverlayEasing::EaseOut,
        );
        let progress = frame.progress;
        let moving = frame.moving;
        let motion = state.clone();
        frame.schedule(window, move |_| motion.borrow_mut().motion.ready_to_open());
        frame.notify(on_transition, window, cx);
        let visible = open || moving;
        let (became_visible, engaged) = {
            let mut state = state.borrow_mut();
            let became_visible = state.sync(visible, open, moving);
            (became_visible, state.engaged)
        };
        let focus = sync_overlay_focus_when(
            ElementId::Name(format!("{id}-focus").into()),
            visible,
            engaged,
            OverlayFocusOptions {
                trap: true,
                initial: initial_focus,
                return_to: return_focus,
            },
            window,
            cx,
        );
        state.borrow_mut().opening_escape = (visible && !engaged).then(|| {
            let dismiss = on_close.clone().filter(|_| open && close_on_escape);
            (focus.clone(), dismiss)
        });
        if became_visible {
            ModalStack::push(&state, window, cx);
        }
        if open && focus_surface {
            window.focus(&focus.surface, cx);
        }
        if !visible && !keep_mounted {
            return div().into_any_element();
        }

        let (outer_scroll, outer_scrollbar) = ScrollContainerState::keyed(
            ElementId::Name(format!("{id}-scroll-handle").into()),
            window,
            cx,
        );
        let viewport = window.viewport_size();
        let outer_width = viewport.width;
        let outer_height = viewport.height;
        let panel_scroll = scrollable.then(|| {
            ScrollContainerState::keyed(
                ElementId::Name(format!("{id}-panel-scroll-handle").into()),
                window,
                cx,
            )
        });
        let theme = cx.theme();
        let style = &theme.modal;
        let desktop = |value| if mobile { None } else { value };
        let margin = margin.unwrap_or(if mobile { Pixels::ZERO } else { style.margin });
        let radius = radius.unwrap_or(if mobile {
            Pixels::ZERO
        } else {
            style.border_radius
        });
        let available_width = (outer_width - margin * 2.0).max(Pixels::ZERO);
        let available_height = (viewport.height - margin * 2.0).max(Pixels::ZERO);
        let resolve_width =
            |length: crate::theme::ModalLength| length.resolve(viewport, available_width);
        let resolve_height =
            |length: crate::theme::ModalLength| length.resolve(viewport, available_height);
        let width = width.or(desktop(style.width).map(resolve_width));
        let min_width = min_width.or_else(|| {
            if scrollable {
                None
            } else {
                style.min_width.map(resolve_width)
            }
        });
        let max_width = max_width.or(style.max_width.map(resolve_width));
        let height = height.or(desktop(style.height).map(resolve_height));
        let min_height = min_height.or(desktop(style.min_height).map(resolve_height));
        let max_height = max_height.or(desktop(style.max_height).map(resolve_height));
        let width = width.or_else(|| mobile.then_some(viewport.width));
        let (min_width, max_width) = if scrollable {
            let max_width = max_width.unwrap_or(available_width).min(available_width);
            (min_width.map(|min| min.min(max_width)), Some(max_width))
        } else {
            let max_width = max_width.map(|max| min_width.map_or(max, |min| max.max(min)));
            (min_width, max_width)
        };
        let max_height = match (mobile, scrollable) {
            (true, _) => Some(max_height.unwrap_or(available_height).min(available_height)),
            (false, true) => Some(max_height.unwrap_or(available_height)),
            _ => max_height,
        };
        let min_height = if mobile {
            min_height.map(|min| min.min(available_height))
        } else {
            min_height
        };
        let max_height = max_height.map(|max| min_height.map_or(max, |min| max.max(min)));
        let height = if mobile {
            Some(
                height
                    .unwrap_or(viewport.height)
                    .min(max_height.unwrap_or(viewport.height))
                    .max(min_height.unwrap_or(Pixels::ZERO)),
            )
        } else {
            height
        };
        let content = div()
            .id(ElementId::Name(format!("{id}-surface-content").into()))
            .relative()
            .flex()
            .flex_col()
            .overflow_hidden()
            .children(children);

        let mut surface = if let Some((scroll, scrollbar)) = panel_scroll {
            let key_scroll = scroll.clone();
            let key_focus = focus.surface.clone();
            scrollbar
                .wrap(
                    content.flex_auto().min_h_0().min_w_0(),
                    &scroll,
                    ScrollAxes::Both,
                    cx,
                )
                .id(ElementId::Name(format!("{id}-surface").into()))
                .max_w_full()
                .on_key_down(move |event, window, cx| {
                    focused_two_axis_scroll_on_key(&key_scroll, &key_focus, event, window, cx)
                })
        } else {
            content
        }
        .flex_shrink_0()
        .overflow_hidden()
        .rounded(radius)
        .bg(theme.color.base_modal)
        .when_some(max_width, |surface, width| surface.max_w(width))
        .when_some(width, |surface, width| surface.w(width))
        .when_some(min_width, |surface, width| surface.min_w(width))
        .when_some(height, |surface, height| surface.h(height))
        .when_some(min_height, |surface, height| surface.min_h(height))
        .when_some(max_height, |surface, height| surface.max_h(height))
        .block_mouse_except_scroll()
        .track_focus(&focus.surface)
        .when(open, |surface| {
            surface
                .role(gpui::Role::Dialog)
                .when_some(accessibility_label, |surface, label| {
                    surface.aria_label(label)
                })
                .a11y_synthetic_children(|tree| tree.parent_node().set_modal())
        })
        .when(mobile, |surface| {
            let reveal = if prefers_reduced_motion(cx) {
                f32::from(open)
            } else {
                progress
            };
            surface.top(height.unwrap_or(viewport.height) * (1.0 - reveal))
        })
        .when(!open, |surface| {
            surface
                .capture_any_mouse_down(|_, _, cx| cx.stop_propagation())
                .capture_any_mouse_up(|_, _, cx| cx.stop_propagation())
        });

        if close_button {
            let on_close = on_close.clone();
            surface = surface.child(
                div()
                    .absolute()
                    .top(px(12.0))
                    .when_else(
                        direction == Direction::Rtl,
                        |button| button.left(px(16.0)),
                        |button| button.right(px(16.0)),
                    )
                    .child(
                        Button::icon(format!("{id}-close"), IconName::Xmark)
                            .accessibility_label("Close")
                            .view(ButtonView::Flat)
                            .size(ButtonSize::L)
                            .on_click(move |_, window, cx| {
                                if let Some(handler) = on_close.as_ref() {
                                    handler(ModalCloseReason::CloseButton, window, cx);
                                }
                            }),
                    ),
            );
        }

        if open
            && close_on_escape
            && let Some(handler) = on_close.clone()
        {
            surface = surface.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if is_escape(event)
                    && ModalStack::top(window, cx).is_some_and(|top| Rc::ptr_eq(&top, &state))
                {
                    cx.stop_propagation();
                    handler(ModalCloseReason::EscapeKey, window, cx);
                }
            });
        }

        let mut veil = div()
            .id(ElementId::Name(format!("{id}-backdrop").into()))
            .absolute()
            .inset_0()
            .occlude()
            .bg(theme.color.sfx_veil);
        if open
            && dismissible
            && let Some(handler) = on_close
        {
            veil = veil.on_any_mouse_down(move |_, window, cx| {
                cx.stop_propagation();
                handler(ModalCloseReason::OutsidePress, window, cx);
            });
        }

        let aligner = div()
            .min_w(outer_width)
            .min_h(outer_height)
            .when(mobile, |aligner| aligner.h(viewport.height))
            .when(scrollable, |aligner| aligner.w_full())
            .p(margin)
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .child(surface);
        let key_scroll = outer_scroll.clone();
        let key_focus = focus.surface.clone();
        let content = div()
            .id(ElementId::Name(format!("{id}-scroll").into()))
            .flex()
            .items_start()
            .child(aligner);
        let content = if mobile {
            content.size_full().into_any_element()
        } else {
            let content = content.on_key_down(move |event, window, cx| {
                focused_two_axis_scroll_on_key(&key_scroll, &key_focus, event, window, cx)
            });
            outer_scrollbar
                .wrap(
                    content.flex_auto().min_h_0().min_w_0(),
                    &outer_scroll,
                    ScrollAxes::Both,
                    cx,
                )
                .size_full()
                .into_any_element()
        };
        let backdrop = div()
            .size_full()
            .opacity(progress)
            .child(veil)
            .child(content);
        window_layer(id, layer::MODAL, Some(focus), backdrop)
            .hide(!visible)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn modal_escape_during_opening_does_not_reach_the_launcher(cx: &mut gpui::TestAppContext) {
        struct Page {
            launcher: FocusHandle,
            open: bool,
            dismissible: bool,
            escaped: usize,
            transitions: Vec<OverlayTransition>,
        }
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let close = cx.weak_entity();
                let transition = cx.weak_entity();
                div()
                    .size_full()
                    .child(
                        div()
                            .id("launcher")
                            .track_focus(&self.launcher)
                            .on_key_down(cx.listener(|page, event, _, _| {
                                if is_escape(event) {
                                    page.escaped += 1;
                                }
                            })),
                    )
                    .child(
                        Modal::new("animated")
                            .open(self.open)
                            .width(px(240.))
                            .height(px(120.))
                            .close_on_escape(self.dismissible)
                            .on_transition(move |phase, _, cx| {
                                let _ =
                                    transition.update(cx, |page, _| page.transitions.push(phase));
                            })
                            .on_close(move |_, cx| {
                                let _ = close.update(cx, |page, cx| {
                                    page.open = false;
                                    cx.notify();
                                });
                            }),
                    )
            }
        }
        cx.update(crate::init);
        for dismissible in [true, false] {
            let (page, cx) = cx.add_window_view(|_, cx| Page {
                launcher: cx.focus_handle(),
                open: false,
                dismissible,
                escaped: 0,
                transitions: Vec::new(),
            });
            cx.update(|window, cx| {
                page.update(cx, |page, cx| {
                    window.focus(&page.launcher, cx);
                    page.open = true;
                    cx.notify();
                })
            });
            cx.run_until_parked();
            let frame = |cx: &mut gpui::VisualTestContext, ms| {
                cx.executor().advance_clock(Duration::from_millis(ms));
                cx.update(|window, cx| window.simulate_next_frame(cx));
                cx.run_until_parked();
            };
            frame(cx, 0);
            frame(cx, 50);
            cx.simulate_keystrokes("escape escape");
            cx.run_until_parked();
            cx.update(|window, cx| {
                let page = page.read(cx);
                assert!(page.launcher.is_focused(window));
                assert_eq!(page.open, !dismissible);
                assert_eq!(page.escaped, 0);
            });
            frame(cx, 160);
            cx.update(|window, cx| {
                let page = page.read(cx);
                assert_eq!(page.launcher.is_focused(window), dismissible);
                use OverlayTransition::*;
                if dismissible {
                    assert_eq!(page.transitions, [Opening, Closing, Closed]);
                } else {
                    assert_eq!(page.transitions, [Opening, Opened]);
                }
            });
            if dismissible {
                cx.simulate_keystrokes("escape");
                cx.update(|_, cx| assert_eq!(page.read(cx).escaped, 1));
            }
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn modal_accessibility_tracks_visibility_and_escape(cx: &mut gpui::TestAppContext) {
        struct Page(bool);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let page = cx.weak_entity();
                div().size_full().child(
                    Modal::new("preferences")
                        .accessibility_label("Preferences")
                        .keep_mounted(true)
                        .disable_transition(true)
                        .open(self.0)
                        .width(px(300.))
                        .height(px(160.))
                        .close_button(true)
                        .on_close(move |_, cx| {
                            let _ = page.update(cx, |page, cx| {
                                page.0 = false;
                                cx.notify();
                            });
                        }),
                )
            }
        }
        cx.update(crate::init);
        let (page, cx) = cx.add_window_view(|_, _| Page(true));
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        for open in [true, false] {
            if !open {
                cx.simulate_keystrokes("escape");
                cx.run_until_parked();
            }
            cx.update(|_, cx| assert_eq!(page.read(cx).0, open));
            let tree = cx
                .update(|window, _| window.debug_a11y_tree_json())
                .unwrap();
            for property in [
                r#""role": "Dialog""#,
                r#""label": "Preferences""#,
                r#""label": "Close""#,
            ] {
                assert_eq!(tree.contains(property), open, "{property} {tree}");
            }
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn modal_scroll_moves_once_per_axis_and_stops_at_the_viewport(cx: &mut gpui::TestAppContext) {
        struct Page(bool, gpui::ScrollHandle);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(
                        crate::ScrollContainer::new("behind")
                            .with_scroll_handle(self.1.clone())
                            .height(px(360.))
                            .child(div().flex_none().h(px(1200.))),
                    )
                    .child(
                        Modal::new("test")
                            .open(true)
                            .disable_transition(true)
                            .margin(px(0.))
                            .scrollable(self.0)
                            .width(px(if self.0 { 320. } else { 800. }))
                            .height(px(if self.0 { 240. } else { 600. }))
                            .child(
                                div()
                                    .debug_selector(|| "body".into())
                                    .flex_none()
                                    .w(px(800.))
                                    .h(px(600.)),
                            ),
                    )
            }
        }
        cx.update(crate::init);
        for inner in [true, false] {
            let behind = gpui::ScrollHandle::new();
            let (_, cx) = cx.add_window_view(|_, _| Page(inner, behind.clone()));
            cx.simulate_resize(gpui::size(px(480.), px(360.)));
            cx.run_until_parked();
            let swipe = |cx: &mut gpui::VisualTestContext, x: f32, y: f32| {
                cx.simulate_event(gpui::ScrollEvent {
                    position: gpui::point(px(240.), px(180.)),
                    delta: gpui::ScrollDelta::Pixels(gpui::point(px(x), px(y))),
                    touch_phase: gpui::TouchPhase::Started,
                    ..Default::default()
                });
                cx.run_until_parked();
                cx.debug_bounds("body").unwrap()
            };
            let start = cx.debug_bounds("body").unwrap();
            let moved = swipe(cx, -17., -39.);
            assert_eq!(moved.left(), start.left() - px(17.));
            assert_eq!(moved.top(), start.top() - px(39.));
            let end = swipe(cx, -1000., -1000.);
            assert_eq!(end.right(), px(if inner { 400. } else { 480. }));
            assert_eq!(end.bottom(), px(if inner { 300. } else { 360. }));
            assert_eq!(swipe(cx, -40., -40.), end);
            assert!(behind.max_offset().y > px(0.));
            assert_eq!(behind.offset().y, px(0.));
            assert_eq!(swipe(cx, 1000., 1000.), start);
        }
    }

    #[test]
    fn modal_defaults() {
        let modal = Modal::new("test");
        assert!(!modal.open);
        assert!(modal.dismissible);
        assert!(modal.close_on_escape);
        assert!(!modal.close_button);
    }

    #[test]
    fn modal_focus_lasts_from_completed_entry_through_exit() {
        let mut focus = ModalState::default();
        assert!(focus.sync(true, true, true));
        assert!(!focus.engaged);
        assert!(!focus.sync(true, false, true));
        assert!(!focus.engaged);
        assert!(!focus.sync(true, true, true));
        assert!(!focus.engaged);
        assert!(!focus.sync(true, true, false));
        assert!(focus.engaged);
        assert!(!focus.sync(true, false, true));
        assert!(focus.engaged);
        assert!(!focus.sync(true, true, true));
        assert!(focus.engaged);
        assert!(!focus.sync(false, false, false));
        assert!(!focus.engaged);
        assert!(focus.sync(true, true, false));
        assert!(focus.engaged);
    }
}
