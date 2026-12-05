//! Gallery section: Popup.
//!
//! Mirrors the Gravity UI Storybook "Popup" stories: the default popup, placement and the
//! optional arrow. The popups are open by default so the screenshot captures the floating panel;
//! the trigger buttons toggle them.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::popup::PopupPlacement;
use gravity_uikit::{Button, Popup};

struct PopupDemo {
    bottom_start: bool,
    bottom_end: bool,
    top: bool,
}

impl PopupDemo {
    fn new() -> Self {
        Self {
            bottom_start: true,
            bottom_end: true,
            top: true,
        }
    }
}

fn panel() -> impl IntoElement {
    div().p(px(10.0)).child(Text::new("Popup content"))
}

impl Render for PopupDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let toggle_start = cx.entity();
        let close_start = cx.entity();
        let toggle_end = cx.entity();
        let close_end = cx.entity();
        let toggle_top = cx.entity();
        let close_top = cx.entity();

        h_flex()
            .gap(px(48.0))
            .items_start()
            .child(
                Popup::new("popup-bottom-start")
                    .open(self.bottom_start)
                    .placement(PopupPlacement::BottomStart)
                    .arrow(true)
                    .trigger(
                        Button::new("popup-bottom-start-trigger")
                            .label(if self.bottom_start {
                                "Hide popup"
                            } else {
                                "Show popup"
                            })
                            .on_click(move |_, _window, cx| {
                                toggle_start.update(cx, |this, cx| {
                                    this.bottom_start = !this.bottom_start;
                                    cx.notify();
                                });
                            }),
                    )
                    .on_dismiss(move |_window, cx| {
                        close_start.update(cx, |this, cx| {
                            this.bottom_start = false;
                            cx.notify();
                        });
                    })
                    .child(panel()),
            )
            .child(
                Popup::new("popup-bottom-end")
                    .open(self.bottom_end)
                    .placement(PopupPlacement::BottomEnd)
                    .trigger(
                        Button::new("popup-bottom-end-trigger")
                            .label(if self.bottom_end {
                                "Hide popup"
                            } else {
                                "Show popup"
                            })
                            .view(ButtonView::Outlined)
                            .on_click(move |_, _window, cx| {
                                toggle_end.update(cx, |this, cx| {
                                    this.bottom_end = !this.bottom_end;
                                    cx.notify();
                                });
                            }),
                    )
                    .on_dismiss(move |_window, cx| {
                        close_end.update(cx, |this, cx| {
                            this.bottom_end = false;
                            cx.notify();
                        });
                    })
                    .child(div().p(px(10.0)).child(Text::new("No arrow"))),
            )
            .child(
                Popup::new("popup-top")
                    .open(self.top)
                    .placement(PopupPlacement::TopStart)
                    .arrow(true)
                    .trigger(
                        Button::new("popup-top-trigger")
                            .label(if self.top { "Hide popup" } else { "Show popup" })
                            .view(ButtonView::Outlined)
                            .on_click(move |_, _window, cx| {
                                toggle_top.update(cx, |this, cx| {
                                    this.top = !this.top;
                                    cx.notify();
                                });
                            }),
                    )
                    .on_dismiss(move |_window, cx| {
                        close_top.update(cx, |this, cx| {
                            this.top = false;
                            cx.notify();
                        });
                    })
                    .child(panel()),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-popup", cx, |_window, _cx| PopupDemo::new());

    v_flex()
        .gap(px(20.0))
        .child(
            Text::new(
                "Floating panel anchored to a trigger: base-float surface, 1px line-generic-solid \
                 border, 4px radius, popup shadow, optional arrow. Click outside or press Escape \
                 to dismiss.",
            )
            .color(TextColor::Secondary),
        )
        .child(div().h(px(60.0)))
        .child(demo)
        .child(div().h(px(220.0)))
}
