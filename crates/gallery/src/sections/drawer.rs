//! Gallery section: Drawer.
//!
//! Mirrors the Gravity UI Storybook "Drawer" stories: a side panel over the veil backdrop.
//! The drawer starts open so the screenshot captures it.

use gpui::{App, ClickEvent, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Button, ButtonView, Drawer, DrawerPlacement};

struct DrawerDemo {
    open: bool,
    placement: DrawerPlacement,
}

impl DrawerDemo {
    fn new() -> Self {
        Self {
            open: true,
            placement: DrawerPlacement::Right,
        }
    }
}

fn open_drawer(
    demo: Entity<DrawerDemo>,
    placement: DrawerPlacement,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, _window, cx| {
        demo.update(cx, |this, cx| {
            this.open = true;
            this.placement = placement;
            cx.notify();
        });
    }
}

impl Render for DrawerDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = cx.entity();

        v_flex()
            .gap(px(16.0))
            .child(
                Text::new(
                    "Gravity Drawer: a side panel on a veil backdrop, with the base-background \
                     surface and modal focus/dismiss behaviour.",
                )
                .color(TextColor::Secondary),
            )
            .child(
                h_flex()
                    .gap(px(12.0))
                    .child(
                        Button::new("drawer-left")
                            .label("Left")
                            .view(ButtonView::Outlined)
                            .on_click(open_drawer(cx.entity(), DrawerPlacement::Left)),
                    )
                    .child(
                        Button::new("drawer-right")
                            .label("Right")
                            .view(ButtonView::Outlined)
                            .on_click(open_drawer(cx.entity(), DrawerPlacement::Right)),
                    )
                    .child(
                        Button::new("drawer-top")
                            .label("Top")
                            .view(ButtonView::Outlined)
                            .on_click(open_drawer(cx.entity(), DrawerPlacement::Top)),
                    )
                    .child(
                        Button::new("drawer-bottom")
                            .label("Bottom")
                            .view(ButtonView::Outlined)
                            .on_click(open_drawer(cx.entity(), DrawerPlacement::Bottom)),
                    ),
            )
            .child(
                Drawer::new("gallery-drawer")
                    .open(self.open)
                    .placement(self.placement)
                    .size(px(400.0))
                    .on_close(move |_window, cx| {
                        close.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .p(px(24.0))
                            .child(Text::new("Drawer title").variant(TextVariant::Subheader2))
                            .child(
                                Text::new(
                                    "Drawer content. Escape or a click on the veil closes the \
                                     panel; the previous focus is restored afterwards.",
                                )
                                .color(TextColor::Secondary),
                            )
                            .child(
                                div()
                                    .h(px(1.0))
                                    .w_full()
                                    .bg(cx.theme().color.line_generic),
                            )
                            .child(Button::new("drawer-inner").label("Drawer action")),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-drawer", cx, |_window, _cx| DrawerDemo::new())
}
