//! Gallery section: Modal.
//!
//! Mirrors the Gravity UI Storybook "Modal" stories: a centered dialog over the veil backdrop.
//! The modal starts open so the screenshot captures it; closing it reveals the trigger row.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Button, ButtonView, Modal};

struct ModalDemo {
    open: bool,
}

impl ModalDemo {
    fn new() -> Self {
        Self { open: true }
    }
}

impl Render for ModalDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = cx.entity();
        let close = cx.entity();
        let close_footer = cx.entity();

        v_flex()
            .gap(px(16.0))
            .child(
                Text::new(
                    "The modal is rendered inside the scrolled gallery section, but paints in a \
                     deferred window-level layer, so the veil covers the whole window.",
                )
                .color(TextColor::Secondary),
            )
            .child(
                h_flex().gap(px(12.0)).child(
                    Button::new("modal-trigger")
                        .label("Open modal")
                        .on_click(move |_, _window, cx| {
                            open.update(cx, |this, cx| {
                                this.open = true;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(
                Modal::new("gallery-modal")
                    .open(self.open)
                    .width(px(420.0))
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
                            .child(Text::new("Modal title").variant(TextVariant::Subheader2))
                            .child(
                                Text::new(
                                    "Gravity modals render an opaque surface on the sfx-veil \
                                     backdrop, centered in the window, with Escape and backdrop \
                                     click dismissal.",
                                )
                                .color(TextColor::Secondary),
                            )
                            .child(
                                h_flex().justify_end().gap(px(8.0)).child(
                                    Button::new("modal-ok")
                                        .label("Got it")
                                        .view(ButtonView::Action)
                                        .on_click(move |_, _window, cx| {
                                            close_footer.update(cx, |this, cx| {
                                                this.open = false;
                                                cx.notify();
                                            });
                                        }),
                                ),
                            ),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-modal", cx, |_window, _cx| ModalDemo::new());
    demo
}
