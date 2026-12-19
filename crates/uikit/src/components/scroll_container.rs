use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Axis, DispatchPhase, Div, ElementId, IntoElement, ParentElement, Pixels,
    Point, RenderOnce, ScrollEvent, ScrollHandle, SharedString, Stateful, Styled, Window, canvas,
    div, point, prelude::*, px,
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

    fn handle_key(
        self,
        scroll: &ScrollHandle,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.vertical() {
            super::scrollbar::vertical_scroll_on_key(scroll, event, true, window, cx);
        }
        if self.horizontal() {
            super::scrollbar::scroll_horizontal_on_key(scroll, event, window, cx);
        }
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
    pub(crate) fn keyed(id: ElementId, window: &mut Window, cx: &mut App) -> (ScrollHandle, Self) {
        window
            .use_keyed_state(id, cx, |_, _| (ScrollHandle::new(), Self::default()))
            .read(cx)
            .clone()
    }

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

#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(no_json, no_register)]
struct ScrollPanelKey(gpui::KeyDownEvent);

impl RenderOnce for ScrollContainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = ElementId::Name(self.id.clone());
        let (state, owned_scroll, focus, was_focused) = window
            .use_keyed_state(id.clone(), cx, |_, cx| {
                (
                    ScrollContainerState::default(),
                    ScrollHandle::new(),
                    cx.focus_handle(),
                    Rc::new(Cell::new(false)),
                )
            })
            .read(cx)
            .clone();
        let scroll = self.scroll.unwrap_or(owned_scroll);
        let axes = self.axes;
        let max = scroll.max_offset();
        let overflow = (axes.vertical() && max.y > Pixels::ZERO)
            || (axes.horizontal() && max.x > Pixels::ZERO);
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
        let action_keys = keys.clone();
        let key_focus = focus.clone();
        let scroll_for_reveal = scroll.clone();
        let panel_focus = focus.clone();
        let reveal = canvas(
            move |bounds, window, cx| {
                let focused = crate::styling::keyboard_focus_visible(&panel_focus, window, cx);
                if !was_focused.replace(focused) && focused {
                    window.request_autoscroll(bounds);
                } else if !focused && panel_focus.contains_focused(window, cx) {
                    reveal_descendant(&scroll_for_reveal, axes, window, cx);
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0();
        let region = state
            .wrap(viewport, &scroll, axes, cx)
            .w_full()
            .id((self.id, 0usize))
            .track_focus(&focus)
            .child(reveal)
            .on_key_down(move |event, window, cx| {
                if key_focus.is_focused(window) && super::scrollbar::is_scroll_key(event) {
                    key_focus.dispatch_action(&ScrollPanelKey(event.clone()), window, cx);
                } else if super::scrollbar::link_scroll_key(event, window) {
                    axes.handle_key(&keys, event, window, cx);
                }
            })
            .on_action(move |action: &ScrollPanelKey, window, cx| {
                cx.propagate();
                axes.handle_key(&action_keys, &action.0, window, cx);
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
    viewport.style().restrict_scroll_to_axis = Some(axes != ScrollAxes::Both);
    viewport.style().allow_concurrent_scroll = Some(axes == ScrollAxes::Both);
    let before = Rc::new(Cell::new(None));
    let snapshot = before.clone();
    let capture_scroll = scroll.clone();
    let wheel_scroll = scroll.clone();
    let viewport = viewport.on_scroll(move |_, _, cx| {
        let Some(previous) = before.take() else {
            return;
        };
        let native_offset = wheel_scroll.offset();
        let target = clamp_offset(native_offset, wheel_scroll.max_offset());
        if target != native_offset {
            wheel_scroll.set_offset(target);
        }
        if target != previous {
            cx.stop_propagation();
        }
    });
    let capture = canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let scroll = capture_scroll.clone();
            let previous = snapshot.clone();
            // GPUI applies its native wheel offset before the viewport's bubble listener.
            window.on_mouse_event(move |_: &ScrollEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    previous.set(Some(scroll.offset()));
                }
            });
        },
    )
    .absolute()
    .size_0();
    (viewport, capture)
}

fn clamp_offset(offset: Point<Pixels>, max: Point<Pixels>) -> Point<Pixels> {
    point(
        offset.x.clamp(-max.x, Pixels::ZERO),
        offset.y.clamp(-max.y, Pixels::ZERO),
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

fn reveal_descendant(scroll: &ScrollHandle, axes: ScrollAxes, window: &mut Window, cx: &mut App) {
    let Some(mut target) = window.take_autoscroll() else {
        return;
    };
    let viewport = scroll.bounds();
    let margin = crate::theme::spacing::X1;
    let delta = axes.delta(point(
        reveal_axis(
            target.left() - margin,
            target.right() + margin,
            viewport.left(),
            viewport.right(),
        ),
        reveal_axis(
            target.top() - margin,
            target.bottom() + margin,
            viewport.top(),
            viewport.bottom(),
        ),
    ));
    let current = scroll.offset();
    let destination = clamp_offset(current + delta, scroll.max_offset());
    if current != destination {
        target.origin += destination - current;
        let scroll = scroll.clone();
        window.defer(cx, move |window, _| {
            scroll.set_offset(destination);
            window.refresh();
        });
    }
    window.request_autoscroll(target);
}

pub(super) fn reveal_axis(start: Pixels, end: Pixels, low: Pixels, high: Pixels) -> Pixels {
    let leading = low - start;
    let trailing = high - end;
    Pixels::ZERO.clamp(leading.min(trailing), leading.max(trailing))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn overlay_overflow_changes_leave_cached_siblings_alone(cx: &mut gpui::TestAppContext) {
        struct Preview(usize);
        impl gpui::Render for Preview {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                self.0 += 1;
                div().size_full()
            }
        }
        struct Page {
            preview: gpui::Entity<Preview>,
            height: Pixels,
            scroll: ScrollHandle,
        }
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut frame = div().w(px(200.)).h(px(100.));
                div()
                    .flex()
                    .size_full()
                    .child(
                        div().w(px(180.)).child(
                            ScrollContainer::new("results")
                                .height(px(100.))
                                .with_scroll_handle(self.scroll.clone())
                                .child(div().flex_none().h(self.height)),
                        ),
                    )
                    .child(self.preview.clone().cached(frame.style().clone()))
            }
        }
        cx.update(crate::init);
        let scroll = ScrollHandle::new();
        let (page, cx) = cx.add_window_view(|_, cx| Page {
            preview: cx.new(|_| Preview(0)),
            height: px(30.),
            scroll: scroll.clone(),
        });
        cx.run_until_parked();
        let renders = cx.update(|_, cx| page.read(cx).preview.read(cx).0);
        assert!(renders > 0);
        for height in [300., 30.] {
            cx.update(|_, cx| {
                page.update(cx, |page, cx| {
                    page.height = px(height);
                    cx.notify();
                })
            });
            cx.run_until_parked();
            assert_eq!(scroll.max_offset().y > Pixels::ZERO, height > 100.);
            cx.update(|_, cx| assert_eq!(page.read(cx).preview.read(cx).0, renders));
        }
    }

    struct Nested {
        axes: ScrollAxes,
        outer: ScrollHandle,
        inner: ScrollHandle,
    }

    impl Render for Nested {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().w(px(200.)).child(
                ScrollContainer::new("outer")
                    .with_scroll_handle(self.outer.clone())
                    .height(px(160.))
                    .child(
                        div().flex_none().child(
                            ScrollContainer::new("inner")
                                .axes(self.axes)
                                .with_scroll_handle(self.inner.clone())
                                .height(px(100.))
                                .child(div().flex_none().w(px(500.)).h(px(320.))),
                        ),
                    )
                    .child(div().flex_none().h(px(400.))),
            )
        }
    }

    fn nested(
        cx: &mut gpui::TestAppContext,
        axes: ScrollAxes,
    ) -> (ScrollHandle, ScrollHandle, &mut gpui::VisualTestContext) {
        cx.update(crate::init);
        let outer = ScrollHandle::new();
        let inner = ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Nested {
            axes,
            outer: outer.clone(),
            inner: inner.clone(),
        });
        (outer, inner, cx)
    }

    fn swipe(cx: &mut gpui::VisualTestContext, x: f32, y: f32) {
        cx.simulate_event(ScrollEvent {
            position: point(px(30.), px(30.)),
            delta: gpui::ScrollDelta::Pixels(point(px(x), px(y))),
            touch_phase: gpui::TouchPhase::Started,
            ..Default::default()
        });
    }

    #[gpui::test]
    fn horizontal_strip_passes_vertical_swipes_to_parent(cx: &mut gpui::TestAppContext) {
        let (outer, inner, cx) = nested(cx, ScrollAxes::Horizontal);
        assert!(inner.max_offset().x > px(100.));
        swipe(cx, -1., -20.);
        assert_eq!(inner.offset(), Point::default());
        assert_eq!(outer.offset().y, px(-20.));
        swipe(cx, -16., -1.);
        assert_eq!(inner.offset().x, px(-16.));
        assert_eq!(outer.offset().y, px(-20.));
    }

    #[gpui::test]
    fn nested_vertical_panels_chain_only_at_the_edge(cx: &mut gpui::TestAppContext) {
        let (outer, inner, cx) = nested(cx, ScrollAxes::Vertical);
        swipe(cx, 0., -500.);
        assert_eq!(inner.offset().y, px(-220.));
        assert_eq!(outer.offset().y, px(0.));
        swipe(cx, 0., -18.);
        assert_eq!(outer.offset().y, px(-18.));
        swipe(cx, 0., 12.);
        assert_eq!(inner.offset().y, px(-208.));
        assert_eq!(outer.offset().y, px(-18.));
    }

    #[gpui::test]
    fn two_axis_panels_keep_diagonal_swipes(cx: &mut gpui::TestAppContext) {
        let (outer, inner, cx) = nested(cx, ScrollAxes::Both);
        swipe(cx, -14., -20.);
        assert_eq!(inner.offset(), point(px(-14.), px(-20.)));
        assert_eq!(outer.offset(), Point::default());
    }

    struct Actions(ScrollHandle, gpui::FocusHandle, Rc<Cell<usize>>);

    impl Render for Actions {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let clicks = self.2.clone();
            ScrollContainer::new("actions")
                .height(px(80.0))
                .with_scroll_handle(self.0.clone())
                .child(div().h(px(160.0)).flex_shrink_0())
                .child(crate::Button::new("save").label("Save"))
                .child(div().h(px(160.0)).flex_shrink_0())
                .child(
                    crate::Link::new("help")
                        .with_focus_handle(self.1.clone())
                        .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                        .child("Help"),
                )
        }
    }

    #[gpui::test]
    fn link_page_keys_scroll_but_button_space_does_not(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let scroll = ScrollHandle::new();
        let clicks = Rc::new(Cell::new(0));
        let (_, cx) =
            cx.add_window_view(|_, cx| Actions(scroll.clone(), cx.focus_handle(), clicks.clone()));
        for _ in 0..2 {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        }
        let button_offset = scroll.offset();
        cx.simulate_keystrokes("space");
        assert_eq!(scroll.offset(), button_offset);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        let bottom = scroll.offset().y;
        cx.simulate_keystrokes("shift-space");
        assert_eq!(scroll.offset().y, bottom + px(70.));
        cx.simulate_keystrokes("space");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("space").unwrap(),
        });
        assert_eq!(clicks.get(), 0);
        assert_eq!(scroll.offset().y, bottom);
        cx.simulate_keystrokes("enter");
        assert_eq!(clicks.get(), 1);
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        assert_eq!(clicks.get(), 1);
        cx.simulate_keystrokes("up");
        assert_eq!(scroll.offset().y, bottom + px(40.));
    }

    #[gpui::test]
    fn enter_release_does_not_follow_focus_to_a_breadcrumb(cx: &mut gpui::TestAppContext) {
        struct Trail(ScrollHandle, Rc<Cell<usize>>);

        impl Render for Trail {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let clicks = self.1.clone();
                let navigation = clicks.clone();
                ScrollContainer::new("panel")
                    .height(px(100.0))
                    .with_scroll_handle(self.0.clone())
                    .child(
                        crate::Link::new("help")
                            .child("Help")
                            .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
                    )
                    .child(
                        crate::Breadcrumbs::new("trail")
                            .item(crate::BreadcrumbItem::new("Root"))
                            .item(crate::BreadcrumbItem::new("Page"))
                            .on_action(move |_, _, _| navigation.set(navigation.get() + 10)),
                    )
                    .child(div().h(px(300.0)).flex_none())
            }
        }

        cx.update(crate::init);
        let scroll = ScrollHandle::new();
        let clicks = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| Trail(scroll.clone(), clicks.clone()));
        let tab = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        };
        tab(cx);
        tab(cx);
        cx.simulate_keystrokes("enter");
        assert_eq!(clicks.get(), 1);
        tab(cx);
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        assert_eq!(clicks.get(), 1);
        cx.simulate_keystrokes("enter");
        assert_eq!(clicks.get(), 11);
        cx.simulate_keystrokes("space");
        assert_eq!(scroll.offset().y, px(-87.5));
    }

    #[gpui::test]
    fn reveal_action_controls(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let scroll = ScrollHandle::new();
        let (_, cx) =
            cx.add_window_view(|_, cx| Actions(scroll.clone(), cx.focus_handle(), Rc::default()));
        let tab = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        };
        tab(cx);
        tab(cx);
        assert!(scroll.offset().y <= px(-80.0));
        tab(cx);
        assert_eq!(scroll.offset().y, -scroll.max_offset().y);
        cx.update(|window, _| {
            scroll.set_offset(Point::default());
            window.refresh();
        });
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, Pixels::ZERO);
        cx.update(|window, cx| window.focus_prev(cx));
        cx.run_until_parked();
        assert!(scroll.offset().y <= px(-80.0));
        assert!(scroll.offset().y > -scroll.max_offset().y);
    }

    #[test]
    fn reveal_nearest_edge_only_when_needed() {
        let delta = |start, end| reveal_axis(px(start), px(end), px(20.0), px(120.0));
        assert_eq!(delta(-30.0, 10.0), px(50.0));
        assert_eq!(delta(100.0, 150.0), px(-30.0));
        assert_eq!(delta(20.0, 80.0), px(0.0));
        assert_eq!(delta(10.0, 130.0), px(0.0));
        assert_eq!(delta(50.0, 180.0), px(-30.0));
    }
}
