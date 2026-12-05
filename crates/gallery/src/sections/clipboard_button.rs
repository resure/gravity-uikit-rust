//! Gallery section: ClipboardButton.
//!
//! Mirrors the Gravity UI Storybook "ClipboardButton" stories: default, sizes, icon positions and
//! the `pending → success → error` icon feedback. The interactive button resets to `pending` after
//! Gravity's 1200ms timeout via [`CopyToClipboardState`].

use std::time::Duration;

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    ButtonSize, ClipboardButton, ClipboardIconPosition, CopyToClipboardState,
    CopyToClipboardStatus, h_flex, v_flex,
};

const DEMO_TEXT: &str = "Gravity UI for GPUI";

struct ClipboardButtonDemo {
    state: CopyToClipboardState,
    last_copied: Option<gpui::SharedString>,
}

impl ClipboardButtonDemo {
    fn reset_after_timeout(&self, generation: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(
                    gravity_uikit::DEFAULT_COPY_TIMEOUT_MS,
                ))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.state.reset_if(generation) {
                    this.last_copied = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl Render for ClipboardButtonDemo {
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

        let mut sizes = h_flex().items_center().gap(px(16.0));
        for (size, name) in [
            (ButtonSize::Xs, "xs"),
            (ButtonSize::S, "s"),
            (ButtonSize::M, "m"),
            (ButtonSize::L, "l"),
            (ButtonSize::Xl, "xl"),
        ] {
            sizes = sizes.child(
                v_flex()
                    .gap(px(6.0))
                    .items_center()
                    .child(caption(name, &theme))
                    .child(
                        ClipboardButton::new(format!("clipboard-size-{name}"), DEMO_TEXT)
                            .size(size),
                    ),
            );
        }

        let status_row = h_flex()
            .items_center()
            .gap(px(12.0))
            .child(
                ClipboardButton::new("clipboard-pending", DEMO_TEXT)
                    .status(CopyToClipboardStatus::Pending),
            )
            .child(
                ClipboardButton::new("clipboard-success", DEMO_TEXT)
                    .status(CopyToClipboardStatus::Success),
            )
            .child(
                ClipboardButton::new("clipboard-error", DEMO_TEXT)
                    .status(CopyToClipboardStatus::Error),
            )
            .child(
                ClipboardButton::new("clipboard-labelled", DEMO_TEXT)
                    .label("Copy token")
                    .size(ButtonSize::M),
            )
            .child(
                ClipboardButton::new("clipboard-icon-end", DEMO_TEXT)
                    .label("Copy token")
                    .icon_position(ClipboardIconPosition::End),
            );

        let interactive_entity = cx.entity().downgrade();
        let interactive = h_flex()
            .items_center()
            .gap(px(12.0))
            .child(
                ClipboardButton::new("clipboard-interactive", DEMO_TEXT)
                    .status(status)
                    .on_copy(move |_text, status, _window, cx| {
                        let _ =
                            interactive_entity.update(cx, |this: &mut ClipboardButtonDemo, cx| {
                                let generation = this.state.set_status(status);
                                this.last_copied = Some(match status {
                                    CopyToClipboardStatus::Pending => "pending".into(),
                                    CopyToClipboardStatus::Success => {
                                        "copied (resets in 1200 ms)".into()
                                    }
                                    CopyToClipboardStatus::Error => "copy failed".into(),
                                });
                                cx.notify();
                                this.reset_after_timeout(generation, cx);
                            });
                    }),
            )
            .child(
                div()
                    .text_variant(TextVariant::Body1, &theme)
                    .text_color(theme.color.text_secondary)
                    .child(self.last_copied.clone().unwrap_or_else(|| {
                        "Click the icon — it copies the text and switches to the check icon".into()
                    })),
            );

        let disabled_row = h_flex()
            .items_center()
            .gap(px(12.0))
            .child(
                ClipboardButton::new("clipboard-disabled", DEMO_TEXT)
                    .label("Disabled")
                    .disabled(true),
            )
            .child(
                ClipboardButton::new("clipboard-no-tooltip", DEMO_TEXT)
                    .has_tooltip(false)
                    .label("No tooltip"),
            );

        v_flex()
            .gap(px(24.0))
            .child(sizes)
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(caption(
                        "Status icons (pending / success / error) and positions",
                        &theme,
                    ))
                    .child(status_row),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(caption(
                        "Interactive (Gravity 1200 ms feedback timeout)",
                        &theme,
                    ))
                    .child(interactive),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(caption("Disabled / tooltip off", &theme))
                    .child(disabled_row),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-clipboard-button", cx, |_, _cx| {
        ClipboardButtonDemo {
            state: CopyToClipboardState::new(),
            last_copied: None,
        }
    })
}
