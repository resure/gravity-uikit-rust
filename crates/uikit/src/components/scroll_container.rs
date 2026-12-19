use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Axis, DispatchPhase, Div, ElementId, IntoElement, ParentElement, Pixels,
    Point, RenderOnce, ScrollHandle, ScrollWheelEvent, SharedString, Size, Stateful, Styled,
    Window, canvas, div, point, prelude::*, px,
};

use crate::theme::{ActiveTheme, Direction, Theme, direction};

use super::scrollbar::{ScrollbarState, horizontal_scroll_origin, overlay_scrollbar};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAxes {
    #[default]
    Vertical,
    Horizontal,
    Both,
}

impl ScrollAxes {
    fn vertical(self) -> bool {
        self != Self::Horizontal
    }

    fn horizontal(self) -> bool {
        self != Self::Vertical
    }

    fn delta(self, delta: Point<Pixels>) -> Point<Pixels> {
        point(
            if self.horizontal() {
                delta.x
            } else {
                Pixels::ZERO
            },
            if self.vertical() {
                delta.y
            } else {
                Pixels::ZERO
            },
        )
    }
}

#[derive(Clone, Default)]
pub struct ScrollContainerState(Rc<ScrollbarState>);

impl ScrollContainerState {
    pub fn wrap(
        &self,
        viewport: Stateful<Div>,
        scroll: &ScrollHandle,
        axes: ScrollAxes,
        cx: &App,
    ) -> Div {
        self.wrap_with_direction(viewport, scroll, axes, direction(cx), cx.theme())
    }

    pub fn wrap_with_direction(
        &self,
        mut viewport: Stateful<Div>,
        scroll: &ScrollHandle,
        axes: ScrollAxes,
        direction: Direction,
        theme: &Theme,
    ) -> Div {
        viewport = match axes {
            ScrollAxes::Vertical => viewport.overflow_y_scroll(),
            ScrollAxes::Horizontal => viewport.overflow_x_scroll(),
            ScrollAxes::Both => viewport.overflow_scroll(),
        };
        let (viewport, capture) = track_scroll_input(viewport.track_scroll(scroll), scroll, axes);
        div()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .min_h_0()
            .child(viewport)
            .child(capture)
            .when(axes.vertical(), |container| {
                container.child(container_scrollbar(
                    scroll.clone(),
                    self.0.clone(),
                    theme,
                    direction,
                    Axis::Vertical,
                ))
            })
            .when(axes.horizontal(), |container| {
                let previous_direction = self.0.previous_horizontal_direction(direction);
                container
                    .child(horizontal_scroll_origin(
                        scroll,
                        previous_direction,
                        direction,
                    ))
                    .child(container_scrollbar(
                        scroll.clone(),
                        self.0.clone(),
                        theme,
                        direction,
                        Axis::Horizontal,
                    ))
            })
    }
}

#[derive(IntoElement)]
pub struct ScrollContainer {
    id: SharedString,
    axes: ScrollAxes,
    scroll: Option<ScrollHandle>,
    height: Option<Pixels>,
    max_height: Option<Pixels>,
    children: Vec<AnyElement>,
}

impl ScrollContainer {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            axes: ScrollAxes::Vertical,
            scroll: None,
            height: None,
            max_height: None,
            children: Vec::new(),
        }
    }

    pub fn axes(mut self, axes: ScrollAxes) -> Self {
        self.axes = axes;
        self
    }

    pub fn with_scroll_handle(mut self, scroll: ScrollHandle) -> Self {
        self.scroll = Some(scroll);
        self
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    pub fn max_height(mut self, height: Pixels) -> Self {
        self.max_height = Some(height);
        self
    }
}

impl ParentElement for ScrollContainer {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(children);
    }
}

impl RenderOnce for ScrollContainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = ElementId::Name(self.id.clone());
        let (state, owned_scroll, focus) = window
            .use_keyed_state(id.clone(), cx, |_, cx| {
                (
                    ScrollContainerState::default(),
                    ScrollHandle::new(),
                    cx.focus_handle(),
                )
            })
            .read(cx)
            .clone();
        let scroll = self.scroll.unwrap_or(owned_scroll);
        let axes = self.axes;
        let max = scroll.max_offset();
        let overflow = (axes.vertical() && max.height > Pixels::ZERO)
            || (axes.horizontal() && max.width > Pixels::ZERO);
        let focus = focus.tab_stop(overflow);
        let viewport = div()
            .id(id)
            .w_full()
            .flex()
            .flex_col()
            .min_w_0()
            .min_h_0()
            .when_some(self.height, Styled::h)
            .when_some(self.max_height, Styled::max_h)
            .children(self.children);
        let keys = scroll.clone();
        let key_focus = focus.clone();
        let region = state
            .wrap(viewport, &scroll, axes, cx)
            .w_full()
            .id((self.id, 0usize))
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                if !key_focus.is_focused(window) {
                    return;
                }
                if axes.vertical() {
                    super::scrollbar::focused_scroll_panel_on_key(
                        &keys, &key_focus, event, window, cx,
                    );
                }
                if axes.horizontal() {
                    super::scrollbar::scroll_horizontal_on_key(&keys, event, window, cx);
                }
            });
        if overflow {
            crate::styling::keyboard_focus_ring(
                region,
                &focus,
                cx.theme().color.line_focus,
                px(-2.0),
                window,
                cx,
            )
        } else {
            region
        }
    }
}

pub(crate) fn track_scroll_input(
    mut viewport: Stateful<Div>,
    scroll: &ScrollHandle,
    axes: ScrollAxes,
) -> (Stateful<Div>, impl IntoElement + use<>) {
    viewport.style().restrict_scroll_to_axis = Some(true);
    viewport.style().allow_concurrent_scroll = Some(axes == ScrollAxes::Both);
    let before = Rc::new(Cell::new(None));
    let snapshot = before.clone();
    let capture_scroll = scroll.clone();
    let wheel_scroll = scroll.clone();
    let viewport = viewport.on_scroll_wheel(move |event, window, cx| {
        let Some((previous, line_height)) = before.take() else {
            return;
        };
        let max = wheel_scroll.max_offset();
        let target = next_offset(
            previous,
            axes.delta(event.delta.pixel_delta(line_height)),
            max,
        );
        let native_offset = wheel_scroll.offset();
        if target != native_offset {
            wheel_scroll.set_offset(target);
        }
        if target != previous {
            if native_offset == previous {
                window.refresh();
            }
            cx.stop_propagation();
        }
    });
    let capture = canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let scroll = capture_scroll.clone();
            let previous = snapshot.clone();
            let line_height = window.line_height();
            // GPUI applies its native wheel offset before the viewport's bubble listener.
            window.on_mouse_event(move |_: &ScrollWheelEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    previous.set(Some((scroll.offset(), line_height)));
                }
            });
        },
    )
    .absolute()
    .size_0();
    (viewport, capture)
}

fn next_offset(current: Point<Pixels>, delta: Point<Pixels>, max: Size<Pixels>) -> Point<Pixels> {
    point(
        (current.x + delta.x).clamp(-max.width, Pixels::ZERO),
        (current.y + delta.y).clamp(-max.height, Pixels::ZERO),
    )
}

pub(crate) fn container_scrollbar(
    scroll: ScrollHandle,
    state: Rc<ScrollbarState>,
    theme: &Theme,
    direction: Direction,
    axis: Axis,
) -> impl IntoElement + use<> {
    overlay_scrollbar(scroll, state, theme, direction, axis)
}
