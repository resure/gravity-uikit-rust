use std::{cell::Cell, rc::Rc};

use gpui::{
    Along, AnyElement, App, Axis, Context, CursorStyle, DispatchPhase, Div, FocusHandle,
    IntoElement, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, RenderOnce, ScrollHandle,
    SharedString, Stateful, Window, canvas, div, prelude::*, px,
};

use gravity_uikit::{
    ActiveTheme, Button, ScrollAxes, ScrollContainerState, h_flex, scroll_horizontal_on_key,
    styling::{keyboard_focus_ring, keyboard_focus_visible, keyed_focus_handle},
    theme::{direction, spacing},
};

use super::{Gallery, SIDEBAR_WIDTH};

#[derive(IntoElement)]
struct HorizontalPreview {
    id: &'static str,
    content: AnyElement,
}

pub(crate) fn horizontal_preview(id: &'static str, content: impl IntoElement) -> impl IntoElement {
    HorizontalPreview {
        id,
        content: content.into_any_element(),
    }
}

impl RenderOnce for HorizontalPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus, reveal) = focus_reveal(format!("{}-preview-focus", self.id), window, cx);
        let (scroll, scrollbar) = window
            .use_keyed_state(self.id, cx, |_, _| {
                (ScrollHandle::new(), ScrollContainerState::default())
            })
            .read(cx)
            .clone();
        let direction = direction(cx);
        let overflow = scroll.max_offset().width > Pixels::ZERO;
        let focusable = overflow || focus.is_focused(window);
        let focus = focus.tab_stop(overflow);
        let viewport = h_flex()
            .id(self.id)
            .w_full()
            .min_w_0()
            .items_start()
            .track_scroll(&scroll)
            .when(direction.is_rtl(), |viewport| {
                viewport.child(div().flex_1())
            })
            .child(self.content)
            .child(focus_scroll_marker(&scroll, Axis::Horizontal));
        let theme = cx.theme();
        let color = theme.color.line_focus;
        let region = scrollbar.wrap(viewport, &scroll, ScrollAxes::Horizontal, cx);
        region.when(focusable, |region| {
            let key_focus = focus.clone();
            keyboard_focus_ring(
                region
                    .child(reveal)
                    .track_focus(&focus)
                    .on_key_down(move |event, window, cx| {
                        if key_focus.is_focused(window) {
                            scroll_horizontal_on_key(&scroll, event, window, cx);
                        }
                    }),
                &focus,
                color,
                px(-2.0),
                window,
                cx,
            )
        })
    }
}

pub(crate) fn focusable_button(
    id: String,
    button: Button,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let (focus, reveal) = focus_reveal(id, window, cx);
    div()
        .relative()
        .child(button.with_focus_handle(focus))
        .child(reveal)
}

pub(crate) fn focus_reveal(
    id: String,
    window: &mut Window,
    cx: &mut App,
) -> (FocusHandle, impl IntoElement + use<>) {
    let state = window.use_keyed_state(SharedString::from(id), cx, |_, cx| {
        (cx.focus_handle(), Rc::new(Cell::new(false)))
    });
    let (focus, previous) = state.read(cx).clone();
    let observed_focus = focus.clone();
    let reveal = canvas(
        move |bounds, window, cx| {
            let focused = keyboard_focus_visible(&observed_focus, window, cx);
            if !previous.replace(focused) && focused {
                window.request_autoscroll(bounds);
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0();
    (focus, reveal)
}

pub(super) fn focus_scroll_marker(scroll: &ScrollHandle, axis: Axis) -> impl IntoElement + use<> {
    let scroll = scroll.clone();
    canvas(
        move |_, window, cx| {
            let Some(target) = window.take_autoscroll() else {
                return;
            };
            let viewport = scroll.bounds();
            if axis == Axis::Horizontal {
                window.request_autoscroll(target);
                if target.top() >= viewport.bottom() || target.bottom() <= viewport.top() {
                    return;
                }
            }
            let target_start = target.origin.along(axis) - spacing::X1;
            let target_end = target.bottom_right().along(axis) + spacing::X1;
            let viewport_start = viewport.origin.along(axis);
            let viewport_end = viewport.bottom_right().along(axis);
            let delta = reveal_delta(target_start, target_end, viewport_start, viewport_end);
            let offset = scroll.offset();
            let destination = offset.apply_along(axis, |current| {
                (current + delta).clamp(-scroll.max_offset().along(axis), Pixels::ZERO)
            });
            if destination != offset {
                let scroll = scroll.clone();
                window.defer(cx, move |window, _| {
                    scroll.set_offset(destination);
                    window.refresh();
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

fn reveal_delta(
    start: Pixels,
    end: Pixels,
    viewport_start: Pixels,
    viewport_end: Pixels,
) -> Pixels {
    let before = start < viewport_start;
    let after = end > viewport_end;
    let fits = end - start <= viewport_end - viewport_start;
    if before == after {
        Pixels::ZERO
    } else if before == fits {
        viewport_start - start
    } else {
        viewport_end - end
    }
}

const SIDEBAR_MIN: Pixels = px(240.0);
const SIDEBAR_SNAP: Pixels = px(30.0);
const STORY_MIN: Pixels = px(100.0);

pub(super) struct SidebarSize {
    preferred: Pixels,
    last_visible: Pixels,
    pub(super) dragging: bool,
}

impl Default for SidebarSize {
    fn default() -> Self {
        Self {
            preferred: px(SIDEBAR_WIDTH),
            last_visible: px(SIDEBAR_WIDTH),
            dragging: false,
        }
    }
}

impl SidebarSize {
    fn maximum(window_width: Pixels) -> Pixels {
        (window_width - STORY_MIN).max(Pixels::ZERO)
    }

    pub(super) fn width(&self, window: &Window) -> Pixels {
        self.preferred
            .min(Self::maximum(window.viewport_size().width))
    }

    pub(super) fn reopen(&mut self) -> bool {
        if self.preferred == Pixels::ZERO {
            self.preferred = self.last_visible;
            true
        } else {
            false
        }
    }

    pub(super) fn collapse(&mut self) {
        self.remember_width();
        self.preferred = Pixels::ZERO;
        self.dragging = false;
    }

    fn drag_to(&mut self, position: Pixels, max: Pixels) {
        self.preferred = if position <= SIDEBAR_SNAP {
            Pixels::ZERO
        } else if position < SIDEBAR_MIN {
            position + (SIDEBAR_MIN - position) * 0.9
        } else {
            position.min(max)
        };
    }

    pub(super) fn finish_drag(&mut self) {
        if self.dragging {
            self.dragging = false;
            self.remember_width();
        }
    }

    fn remember_width(&mut self) {
        if self.preferred > Pixels::ZERO {
            self.last_visible = self.preferred;
        }
    }

    fn resize_key(&mut self, key: &str, width: Pixels, max: Pixels, step: Pixels) -> bool {
        let min = SIDEBAR_MIN.min(max);
        self.preferred = match key {
            "home" => Pixels::ZERO,
            "end" => max,
            "right" => (width + step).clamp(min, max),
            "left" if width - step < min => Pixels::ZERO,
            "left" => width - step,
            _ => return false,
        };
        self.remember_width();
        true
    }
}

impl Gallery {
    pub(super) fn sidebar_divider(
        &self,
        width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (focus, focused) = keyed_focus_handle("gallery-sidebar-divider".into(), window, cx);
        let accent = cx.theme().color.text_link;
        let owner = cx.weak_entity();
        let collapsed = width == Pixels::ZERO;
        div()
            .id("gallery-sidebar-divider")
            .group("gallery-sidebar-divider")
            .absolute()
            .top_0()
            .bottom_0()
            .left((width - px(4.0)).max(Pixels::ZERO))
            .w(px(10.0))
            .occlude()
            .cursor(CursorStyle::ResizeLeftRight)
            .track_focus(&focus.tab_stop(true))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.sidebar_size.dragging = true;
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                if (gpui::Modifiers {
                    shift: false,
                    ..key.modifiers
                })
                .modified()
                {
                    return;
                }
                let width = this.sidebar_size.width(window);
                let max = SidebarSize::maximum(window.viewport_size().width);
                let step = px(if key.modifiers.shift { 50.0 } else { 10.0 });
                if this.sidebar_size.resize_key(&key.key, width, max, step) {
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(if collapsed { px(0.0) } else { px(3.0) })
                    .w(px(if focused { 4.0 } else { 1.0 }))
                    .bg(accent)
                    .when(!focused && !self.sidebar_size.dragging, |line| {
                        line.opacity(0.0)
                    })
                    .group_hover("gallery-sidebar-divider", |line| line.opacity(1.0)),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| {
                        let movement = owner.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            if phase != DispatchPhase::Capture {
                                return;
                            }
                            let _ = movement.update(cx, |this, cx| {
                                if this.sidebar_size.dragging {
                                    if event.pressed_button == Some(MouseButton::Left) {
                                        let max =
                                            SidebarSize::maximum(window.viewport_size().width);
                                        this.sidebar_size.drag_to(event.position.x, max);
                                    } else {
                                        this.sidebar_size.finish_drag();
                                    }
                                    cx.stop_propagation();
                                    cx.notify();
                                }
                            });
                        });
                        let release = owner.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase != DispatchPhase::Capture || event.button != MouseButton::Left
                            {
                                return;
                            }
                            let _ = release.update(cx, |this, cx| {
                                if this.sidebar_size.dragging {
                                    this.sidebar_size.finish_drag();
                                    cx.stop_propagation();
                                    cx.notify();
                                }
                            });
                        });
                    },
                )
                .absolute()
                .size_0(),
            )
    }
}

pub(super) fn scroll_pane(
    viewport: Stateful<Div>,
    scroll: &ScrollHandle,
    scrollbar: &ScrollContainerState,
    cx: &App,
) -> Div {
    scrollbar
        .wrap(viewport, scroll, ScrollAxes::Vertical, cx)
        .flex_1()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn preview_tab_reveals_overflowing_region(cx: &mut gpui::TestAppContext) {
        struct Story(ScrollHandle);

        impl Render for Story {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .id("story")
                    .w(px(180.0))
                    .h(px(100.0))
                    .overflow_y_scroll()
                    .track_scroll(&self.0)
                    .child(div().h(px(300.0)))
                    .child(horizontal_preview(
                        "wide",
                        div().flex_none().w(px(500.0)).h(px(60.0)),
                    ))
                    .child(focus_scroll_marker(&self.0, Axis::Vertical))
            }
        }

        cx.update(gravity_uikit::init);
        let scroll = ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Story(scroll.clone()));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, px(0.0));
        cx.update(|window, _| window.focus_next());
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, px(-260.0));
    }

    #[test]
    fn focus_reveal_moves_to_the_nearest_edge() {
        let delta = |start, end| reveal_delta(px(start), px(end), px(0.0), px(100.0));
        assert_eq!(delta(20.0, 50.0), px(0.0));
        assert_eq!(delta(-20.0, 50.0), px(20.0));
        assert_eq!(delta(80.0, 110.0), px(-10.0));
        assert_eq!(delta(-20.0, 120.0), px(0.0));
        assert_eq!(delta(110.0, 250.0), px(-110.0));
        assert_eq!(delta(-160.0, -30.0), px(130.0));
    }

    #[test]
    fn collapsing_during_drag_restores_the_last_committed_width() {
        let mut sidebar = SidebarSize::default();
        let max = px(800.0);
        sidebar.dragging = true;
        sidebar.drag_to(px(440.0), max);
        sidebar.finish_drag();

        sidebar.dragging = true;
        sidebar.drag_to(px(65.0), max);
        assert_eq!(sidebar.preferred, px(222.5));
        sidebar.drag_to(px(18.0), max);
        sidebar.finish_drag();

        assert_eq!(sidebar.preferred, Pixels::ZERO);
        assert!(sidebar.reopen());
        assert_eq!(sidebar.preferred, px(440.0));
    }
}
