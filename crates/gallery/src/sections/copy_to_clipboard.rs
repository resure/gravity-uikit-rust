//! Gallery section: CopyToClipboard.
//!
//! The web component is a render-prop helper (no visuals of its own), so the gallery demonstrates
//! the ported API: the `pending` / `success` / `error` [`CopyToClipboardStatus`] model,
//! [`gravity_uikit::copy_text`] and the [`CopyToClipboardState`] timeout state machine. Copying for
//! real writes to the OS clipboard (GPUI `App::write_to_clipboard`).

use std::time::Duration;

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Button, ButtonSize, ButtonView, CopyToClipboardState, CopyToClipboardStatus,
    DEFAULT_COPY_TIMEOUT_MS, h_flex, v_flex,
};

const SNIPPET: &str = "gravity_uikit::init_with_mode(cx, ThemeMode::Dark);";

struct CopyToClipboardDemo {
    state: CopyToClipboardState,
    copies: u32,
}

impl CopyToClipboardDemo {
    fn schedule_reset(&self, generation: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(DEFAULT_COPY_TIMEOUT_MS))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.state.reset_if(generation) {
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl Render for CopyToClipboardDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let status = self.state.status();

        let caption = move |text: &'static str, theme: &Theme| {
            div()
                .text_variant(TextVariant::Caption2, theme)
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.color.text_hint)
                .child(text)
        };

        let status_color = match status {
            CopyToClipboardStatus::Pending => theme.color.text_secondary,
            CopyToClipboardStatus::Success => theme.color.text_positive,
            CopyToClipboardStatus::Error => theme.color.text_danger,
        };

        let status_row = h_flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .text_variant(TextVariant::Body1, &theme)
                    .text_color(theme.color.text_secondary)
                    .child("Status:"),
            )
            .child(
                div()
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(theme.radius.s)
                    .bg(theme.color.base_generic)
                    .text_variant(TextVariant::CodeInline1, &theme)
                    .text_color(status_color)
                    .child(status.name()),
            )
            .child(
                div()
                    .text_variant(TextVariant::Body1, &theme)
                    .text_color(theme.color.text_hint)
                    .child(format!("copies: {}", self.copies)),
            );

        let snippet = div()
            .id("copy-to-clipboard-snippet")
            .w(px(520.0))
            .px(px(12.0))
            .py(px(8.0))
            .rounded(theme.radius.m)
            .bg(theme.color.base_generic)
            .text_variant(TextVariant::Code2, &theme)
            .text_color(theme.color.text_primary)
            .child(SNIPPET);

        let buttons = h_flex()
            .items_center()
            .gap(px(8.0))
            .child(
                Button::new("copy-success")
                    .label("Copy snippet")
                    .start_icon(IconName::Copy)
                    .on_click(cx.listener(|this, _, _window, cx| {
                        let generation = this.state.copy(cx, SNIPPET);
                        this.copies += 1;
                        cx.notify();
                        this.schedule_reset(generation, cx);
                    })),
            )
            .child(
                Button::new("copy-error")
                    .label("Simulate error")
                    .view(ButtonView::OutlinedDanger)
                    .on_click(cx.listener(|this, _, _window, cx| {
                        let generation = this.state.set_status(CopyToClipboardStatus::Error);
                        cx.notify();
                        this.schedule_reset(generation, cx);
                    })),
            )
            .child(
                Button::new("copy-reset")
                    .label("Reset")
                    .view(ButtonView::Flat)
                    .size(ButtonSize::M)
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.state.reset();
                        cx.notify();
                    })),
            );

        let timeline = h_flex().items_center().gap(px(8.0));
        let mut timeline = timeline;
        for status in [
            CopyToClipboardStatus::Pending,
            CopyToClipboardStatus::Success,
            CopyToClipboardStatus::Error,
        ] {
            let active = status == self.state.status();
            timeline = timeline.child(
                div()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(theme.radius.m)
                    .border_1()
                    .border_color(if active {
                        theme.color.line_brand
                    } else {
                        theme.color.line_generic
                    })
                    .when(active, |element| element.bg(theme.color.base_selection))
                    .text_variant(TextVariant::Body1, &theme)
                    .text_color(if active {
                        theme.color.text_brand_heavy
                    } else {
                        theme.color.text_secondary
                    })
                    .child(status.name()),
            );
        }

        v_flex()
            .gap(px(24.0))
            .child(snippet)
            .child(status_row)
            .child(buttons)
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(caption("pending → success | error → pending", &theme))
                    .child(timeline)
                    .child(
                        div()
                            .text_variant(TextVariant::Body1, &theme)
                            .text_color(theme.color.text_secondary)
                            .child(
                                "The component is a helper: call CopyToClipboardState::copy (or \
                                 gravity_uikit::copy_text) from any on_click; the app owns the \
                                 1200 ms reset timer.",
                            ),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-copy-to-clipboard", cx, |_, _cx| {
        CopyToClipboardDemo {
            state: CopyToClipboardState::new(),
            copies: 0,
        }
    })
}
