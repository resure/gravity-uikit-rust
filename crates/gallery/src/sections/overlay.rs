//! Gallery section: Overlay.
//!
//! Mirrors the Gravity UI Storybook "Overlay" stories: the `base` and `float` backgrounds and
//! the visible/hidden states, including an interactive example.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Button, Overlay, OverlayBackground};

struct OverlayDemo {
    visible: bool,
}

impl OverlayDemo {
    fn new() -> Self {
        Self { visible: true }
    }
}

impl Render for OverlayDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let demo = cx.entity();

        v_flex()
            .gap(px(12.0))
            .child(
                h_flex().items_center().gap(px(12.0)).child(
                    Button::new("overlay-toggle")
                        .label(if self.visible {
                            "Hide overlay"
                        } else {
                            "Show overlay"
                        })
                        .on_click(move |_, _window, cx| {
                            demo.update(cx, |this, cx| {
                                this.visible = !this.visible;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(
                div()
                    .relative()
                    .h(px(180.0))
                    .w_full()
                    .rounded(px(8.0))
                    .overflow_hidden()
                    .bg(theme.color.base_generic)
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .p(px(16.0))
                            .child(Text::new("Section content behind the overlay")),
                    )
                    .child(
                        Overlay::new(OverlayBackground::Base)
                            .visible(self.visible)
                            .child(Text::new("Overlay content")),
                    ),
            )
    }
}

/// A static overlay preview: a panel with the overlay always visible.
fn static_overlay(
    title: &'static str,
    background: OverlayBackground,
    panel_background: gpui::Hsla,
) -> impl IntoElement {
    div()
        .relative()
        .flex_1()
        .h(px(180.0))
        .rounded(px(8.0))
        .overflow_hidden()
        .bg(panel_background)
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(Text::new("Behind the overlay")),
        )
        .child(
            Overlay::new(background)
                .visible(true)
                .child(Text::new(title).variant(TextVariant::Subheader3)),
        )
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-overlay", cx, |_window, _cx| OverlayDemo::new());
    let panel_background = cx.theme().color.base_generic.into();

    v_flex()
        .gap(px(20.0))
        .child(
            Text::new("Background: base / float, always visible")
                .variant(TextVariant::Subheader3)
                .color(TextColor::Secondary),
        )
        .child(
            h_flex()
                .gap(px(16.0))
                .child(static_overlay(
                    "Base",
                    OverlayBackground::Base,
                    panel_background,
                ))
                .child(static_overlay(
                    "Float",
                    OverlayBackground::Float,
                    panel_background,
                )),
        )
        .child(
            Text::new("Interactive: visible prop")
                .variant(TextVariant::Subheader3)
                .color(TextColor::Secondary),
        )
        .child(demo)
}
