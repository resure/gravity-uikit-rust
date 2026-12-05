//! Gallery section: Dialog.
//!
//! Mirrors the Gravity UI Storybook "Dialog" stories: header, body and footer controls over the
//! modal backdrop. The dialog starts open so the screenshot captures it.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Button, Dialog};

struct DialogDemo {
    open: bool,
}

impl DialogDemo {
    fn new() -> Self {
        Self { open: true }
    }
}

impl Render for DialogDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = cx.entity();
        let close = cx.entity();
        let cancel = cx.entity();
        let apply = cx.entity();

        v_flex()
            .gap(px(16.0))
            .child(
                Text::new(
                    "Gravity Dialog: subheader-3 caption, body and right-aligned Cancel/Apply \
                     buttons, with a flat close button in the top-right corner.",
                )
                .color(TextColor::Secondary),
            )
            .child(
                h_flex().child(Button::new("dialog-trigger").label("Open dialog").on_click(
                    move |_, _window, cx| {
                        open.update(cx, |this, cx| {
                            this.open = true;
                            cx.notify();
                        });
                    },
                )),
            )
            .child(
                Dialog::new("gallery-dialog")
                    .open(self.open)
                    .on_close(move |_window, cx| {
                        close.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    })
                    .caption("Header")
                    .body(
                        div()
                            .w(px(300.0))
                            .min_h(px(60.0))
                            .p(px(10.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.0))
                            .border_1()
                            .border_dashed()
                            .border_color(cx.theme().color.line_generic)
                            .bg(cx.theme().color.base_generic)
                            .child(Text::new("Content")),
                    )
                    .cancel_button("Cancel", move |_window, cx| {
                        cancel.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    })
                    .apply_button("Apply", move |_window, cx| {
                        apply.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    }),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-dialog", cx, |_window, _cx| DialogDemo::new());
    demo
}
