use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, BorderStyle, Bounds, BoxShadow, Corners, CursorStyle, DispatchPhase, Div, ElementId,
    HitboxBehavior, Hsla, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    Size, Window, canvas, div, hsla, linear_color_stop, linear_gradient, point, prelude::*, px,
    quad, rgb, size,
};

use crate::styling::{keyboard_focus_ring, keyed_focus_handle, pointer_focus};

use super::color::Hsva;

type ColorChange = Rc<dyn Fn(Hsva, &mut Window, &mut App)>;

const RADIUS: Pixels = px(4.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Surface {
    Saturation,
    Hue,
    Alpha,
}

impl Surface {
    fn name(self) -> &'static str {
        match self {
            Self::Saturation => "saturation",
            Self::Hue => "hue",
            Self::Alpha => "alpha",
        }
    }

    fn height(self) -> Pixels {
        match self {
            Self::Saturation => px(200.0),
            Self::Hue | Self::Alpha => px(8.0),
        }
    }

    fn at(self, current: Hsva, bounds: Bounds<Pixels>, position: Point<Pixels>) -> Hsva {
        let x = ((position.x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
        let y = ((position.y - bounds.top()) / bounds.size.height).clamp(0.0, 1.0);
        match self {
            Self::Saturation => Hsva {
                s: x,
                v: 1.0 - y,
                ..current
            },
            Self::Hue => Hsva { h: x, ..current },
            Self::Alpha => Hsva { a: x, ..current },
        }
    }

    fn step(self, current: Hsva, key: &str) -> Option<Hsva> {
        let mut next = current;
        let left = key == "left";
        let horizontal = left || key == "right";
        let step = if left || key == "down" { -0.01 } else { 0.01 };
        match self {
            Self::Saturation if horizontal => next.s += step,
            Self::Saturation if key == "up" || key == "down" => next.v += step,
            Self::Hue if horizontal => next.h += step,
            Self::Alpha if horizontal => next.a += step,
            _ => return None,
        }
        for channel in [&mut next.h, &mut next.s, &mut next.v, &mut next.a] {
            *channel = channel.clamp(0.0, 1.0);
        }
        Some(next)
    }

    pub(super) fn render(
        self,
        id: &str,
        color: Hsva,
        drag: Rc<Cell<Option<Self>>>,
        change: ColorChange,
        theme: &crate::Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let element_id = ElementId::Name(format!("{id}-{}", self.name()).into());
        let focus = keyed_focus_handle(element_id, window, cx).0.tab_stop(true);
        let key_change = change.clone();
        let pointer_focus_handle = focus.clone();
        let shadow = theme.color.sfx_shadow;
        let field = div()
            .relative()
            .w_full()
            .h(self.height())
            .rounded(RADIUS)
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                if let Some(next) = self.step(color, &event.keystroke.key) {
                    window.prevent_default();
                    cx.stop_propagation();
                    key_change(next, window, cx);
                }
            })
            .child(
                canvas(
                    move |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hitbox, window, _| {
                        self.paint(color, bounds, shadow.into(), window);
                        window.set_cursor_style(CursorStyle::Arrow, &hitbox);
                        let press_drag = drag.clone();
                        let press_change = change.clone();
                        let focus = pointer_focus_handle.clone();
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                            if phase != DispatchPhase::Bubble
                                || event.button != MouseButton::Left
                                || !hitbox.is_hovered(window)
                            {
                                return;
                            }
                            pointer_focus(window, cx);
                            focus.focus(window, cx);
                            press_drag.set(Some(self));
                            press_change(self.at(color, bounds, event.position), window, cx);
                            window.prevent_default();
                            cx.stop_propagation();
                        });

                        let move_drag = drag.clone();
                        let move_change = change.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            if phase == DispatchPhase::Capture && move_drag.get() == Some(self) {
                                if event.pressed_button == Some(MouseButton::Left) {
                                    move_change(self.at(color, bounds, event.position), window, cx);
                                } else {
                                    move_drag.set(None);
                                }
                            }
                        });

                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, _| {
                            if phase == DispatchPhase::Capture
                                && event.button == MouseButton::Left
                                && drag.get() == Some(self)
                            {
                                drag.set(None);
                            }
                        });
                    },
                )
                .size_full(),
            );
        keyboard_focus_ring(field, &focus, theme.color.line_focus, px(2.0), window, cx)
    }

    fn paint(self, color: Hsva, bounds: Bounds<Pixels>, shadow: Hsla, window: &mut Window) {
        let white = rgb(0xffffff);
        let black: Hsla = rgb(0x000000).into();
        let hue = hsla(color.h.rem_euclid(1.0), 1.0, 0.5, 1.0);
        let color_without_alpha = Hsva { a: 1.0, ..color }.hsla();
        let radius = Corners::all(RADIUS);
        let (pointer_x, pointer_y, pointer_color) = match self {
            Self::Saturation => {
                paint(bounds, radius, gradient(90.0, white, hue), window);
                paint(
                    bounds,
                    radius,
                    gradient(180.0, black.opacity(0.0), black),
                    window,
                );
                (color.s, 1.0 - color.v, color_without_alpha)
            }
            Self::Hue => {
                let stops = [
                    (0.0, rgb(0xff0000)),
                    (0.17, rgb(0xffff00)),
                    (0.33, rgb(0x00ff00)),
                    (0.50, rgb(0x00ffff)),
                    (0.67, rgb(0x0000ff)),
                    (0.83, rgb(0xff00ff)),
                    (1.0, rgb(0xff0000)),
                ];
                for (index, segment) in stops.windows(2).enumerate() {
                    let [(start, from), (end, to)] = [segment[0], segment[1]];
                    let left = if index == 0 { RADIUS } else { px(0.0) };
                    let right = if index == stops.len() - 2 {
                        RADIUS
                    } else {
                        px(0.0)
                    };
                    paint(
                        Bounds::new(
                            point(bounds.left() + bounds.size.width * start, bounds.top()),
                            size(bounds.size.width * (end - start), bounds.size.height),
                        ),
                        Corners {
                            top_left: left,
                            top_right: right,
                            bottom_right: right,
                            bottom_left: left,
                        },
                        gradient(90.0, from, to),
                        window,
                    );
                }
                (color.h, 0.5, hue)
            }
            Self::Alpha => {
                checkerboard(
                    bounds,
                    RADIUS,
                    size(px(8.0), px(4.0)),
                    rgb(0xebebeb).into(),
                    window,
                );
                paint(
                    bounds,
                    radius,
                    gradient(90.0, color_without_alpha.opacity(0.0), color_without_alpha),
                    window,
                );
                (color.a, 0.5, Hsla::transparent_black())
            }
        };
        let pointer = Bounds::new(
            point(
                bounds.left() + bounds.size.width * pointer_x - px(8.0),
                bounds.top() + bounds.size.height * pointer_y - px(8.0),
            ),
            size(px(16.0), px(16.0)),
        );
        let circle = Corners::all(px(8.0));
        window.paint_drop_shadows(
            pointer,
            circle,
            &[BoxShadow {
                inset: false,
                color: shadow,
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(2.5),
                spread_radius: px(0.0),
            }],
        );
        window.paint_quad(quad(
            pointer,
            circle,
            pointer_color,
            px(4.0),
            white,
            BorderStyle::Solid,
        ));
    }
}

fn gradient(angle: f32, start: impl Into<Hsla>, end: impl Into<Hsla>) -> gpui::Background {
    linear_gradient(
        angle,
        linear_color_stop(start, 0.0),
        linear_color_stop(end, 1.0),
    )
}

fn paint(
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    background: impl Into<gpui::Background>,
    window: &mut Window,
) {
    window.paint_quad(quad(
        bounds,
        corners,
        background,
        px(0.0),
        Hsla::transparent_black(),
        BorderStyle::Solid,
    ));
}

pub(super) fn checkerboard(
    bounds: Bounds<Pixels>,
    radius: Pixels,
    cell: Size<Pixels>,
    gray: Hsla,
    window: &mut Window,
) {
    paint(bounds, Corners::all(radius), rgb(0xffffff), window);
    let columns = (bounds.size.width / cell.width).ceil() as usize;
    let rows = (bounds.size.height / cell.height).ceil() as usize;

    for row in 0..rows {
        for column in (row % 2..columns).step_by(2) {
            let x = cell.width * column as f32;
            let y = cell.height * row as f32;
            let corner = |at_corner| if at_corner { radius } else { px(0.0) };
            paint(
                Bounds::new(
                    bounds.origin + point(x, y),
                    size(
                        cell.width.min(bounds.size.width - x),
                        cell.height.min(bounds.size.height - y),
                    ),
                ),
                Corners {
                    top_left: corner(row == 0 && column == 0),
                    top_right: corner(row == 0 && column == columns - 1),
                    bottom_right: corner(row == rows - 1 && column == columns - 1),
                    bottom_left: corner(row == rows - 1 && column == 0),
                },
                gray,
                window,
            );
        }
    }
}
