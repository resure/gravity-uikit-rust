//! Gallery section: Switch.
//!
//! Mirrors the Gravity UI Storybook "Switch" stories: sizes, checked/disabled states, labels,
//! loading and a live controlled example.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Switch, SwitchSize, Text, TextColor, TextVariant};

/// A controlled switch demonstrating the `checked` + `on_change` loop.
struct SwitchDemo {
    checked: bool,
}

impl Render for SwitchDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let small_demo = cx.entity();
        let large_demo = small_demo.clone();
        h_flex()
            .gap(px(24.0))
            .child(
                Switch::new("controlled-switch")
                    .label(if self.checked { "On" } else { "Off" })
                    .checked(self.checked)
                    .on_change(move |checked, _window, cx| {
                        small_demo.update(cx, |this, cx| {
                            this.checked = checked;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Switch::new("controlled-switch-l")
                    .label("Size l")
                    .size(SwitchSize::L)
                    .checked(self.checked)
                    .on_change(move |checked, _window, cx| {
                        large_demo.update(cx, |this, cx| {
                            this.checked = checked;
                            cx.notify();
                        });
                    }),
            )
    }
}

fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

/// Gravity's "Size" story: one line per size.
fn size_row(size: SwitchSize, label: &'static str) -> impl IntoElement {
    h_flex()
        .items_center()
        .gap(px(24.0))
        .child(caption(label))
        .child(
            Switch::new(format!("switch-size-{}", size.name()))
                .size(size)
                .label(label),
        )
        .child(
            Switch::new(format!("switch-size-checked-{}", size.name()))
                .size(size)
                .label(label)
                .checked(true),
        )
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-switch", cx, |_, _| {
        SwitchDemo { checked: true }
    });

    v_flex()
        .gap(px(20.0))
        .child(caption("Size"))
        .child(size_row(SwitchSize::S, "Size s"))
        .child(size_row(SwitchSize::M, "Size m"))
        .child(size_row(SwitchSize::L, "Size l"))
        .child(div().pt(px(8.0)).child(caption("Disabled")))
        .child(
            h_flex()
                .gap(px(24.0))
                .child(
                    Switch::new("switch-disabled")
                        .label("Unchecked")
                        .disabled(true),
                )
                .child(
                    Switch::new("switch-disabled-checked")
                        .label("Checked")
                        .checked(true)
                        .disabled(true),
                ),
        )
        .child(div().pt(px(8.0)).child(caption("Loading")))
        .child(
            h_flex()
                .gap(px(24.0))
                .child(
                    Switch::new("switch-loading")
                        .label("Loading…")
                        .size(SwitchSize::L)
                        .loading(true),
                )
                .child(
                    Switch::new("switch-loading-checked")
                        .label("Loading…")
                        .size(SwitchSize::L)
                        .checked(true)
                        .loading(true),
                ),
        )
        .child(div().pt(px(8.0)).child(caption("Controlled")))
        .child(demo)
}
