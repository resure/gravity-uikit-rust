//! Gallery section: Sheet.
//!
//! The mobile-style bottom sheet adapted to desktop: a bottom-anchored panel with rounded top
//! corners and a drag handle. The sheet starts open so the screenshot captures it.

use gpui::{App, Context, IntoElement, Render, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Button, ButtonView, Sheet};

struct SheetDemo {
    open: bool,
}

impl SheetDemo {
    fn new() -> Self {
        Self { open: true }
    }
}

impl Render for SheetDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = cx.entity();
        let close = cx.entity();

        v_flex()
            .gap(px(16.0))
            .child(
                Text::new(
                    "Gravity Sheet adapted to desktop: a bottom-anchored 20px-radius panel with \
                     a 40×4 drag handle, a centered title and scrollable content.",
                )
                .color(TextColor::Secondary),
            )
            .child(
                h_flex().child(
                    Button::new("sheet-trigger")
                        .label("Open sheet")
                        .on_click(move |_, _window, cx| {
                            open.update(cx, |this, cx| {
                                this.open = true;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(
                Sheet::new("gallery-sheet")
                    .open(self.open)
                    .title("Sheet title")
                    .max_width(px(720.0))
                    .on_close(move |_window, cx| {
                        close.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    })
                    .child(
                        v_flex()
                            .gap(px(12.0))
                            .child(
                                Text::new(
                                    "Sheet content. On mobile this window slides up from the \
                                     bottom and can be dismissed with a swipe; on desktop it is \
                                     dismissed with Escape or a backdrop click.",
                                )
                                .color(TextColor::Secondary),
                            )
                            .child(
                                Text::new(
                                    "The top bar carries the drag handle from Gravity's Sheet; \
                                     the content area scrolls when it overflows 90% of the window \
                                     height.",
                                )
                                .color(TextColor::Secondary),
                            )
                            .child(
                                h_flex().gap(px(8.0)).child(
                                    Button::new("sheet-inner")
                                        .label("Sheet action")
                                        .view(ButtonView::Outlined)
                                        .size(ButtonSize::M),
                                ),
                            ),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-sheet", cx, |_window, _cx| SheetDemo::new());
    demo
}
