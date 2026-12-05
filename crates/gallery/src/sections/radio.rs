//! Gallery section: Radio.
//!
//! Mirrors the Gravity UI Storybook "Radio" stories: sizes, checked/disabled states and a live
//! controlled example.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Radio, RadioSize, Text, TextColor, TextVariant};

/// A controlled radio demonstrating the `checked` + `on_change` loop (a standalone radio cannot be
/// unchecked by clicking it, so the demo offers a button-like toggle through the label text).
struct RadioDemo {
    checked: bool,
}

impl Render for RadioDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected_demo = cx.entity();
        let other_demo = selected_demo.clone();
        h_flex()
            .gap(px(24.0))
            .child(
                Radio::new("controlled-radio")
                    .label(if self.checked {
                        "Selected"
                    } else {
                        "Not selected"
                    })
                    .checked(self.checked)
                    .on_change(move |checked, _window, cx| {
                        selected_demo.update(cx, |this, cx| {
                            this.checked = checked;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Radio::new("unselected-radio")
                    .label("Another option")
                    .checked(!self.checked)
                    .on_change(move |checked, _window, cx| {
                        other_demo.update(cx, |this, cx| {
                            this.checked = !checked;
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

/// Gravity's "Size" story: one line per size with a checked and an unchecked radio.
fn size_row(size: RadioSize) -> impl IntoElement {
    h_flex()
        .items_center()
        .gap(px(24.0))
        .child(
            Radio::new(format!("radio-unchecked-{}", size.name()))
                .label(format!("Size {}", size.name()))
                .size(size),
        )
        .child(
            Radio::new(format!("radio-checked-{}", size.name()))
                .label(format!("Size {}", size.name()))
                .size(size)
                .checked(true),
        )
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-radio", cx, |_, _| RadioDemo { checked: true });

    v_flex()
        .gap(px(20.0))
        .child(caption("Size"))
        .child(size_row(RadioSize::M))
        .child(size_row(RadioSize::L))
        .child(size_row(RadioSize::Xl))
        .child(div().pt(px(8.0)).child(caption("Disabled")))
        .child(
            h_flex()
                .gap(px(24.0))
                .child(
                    Radio::new("radio-disabled")
                        .label("Unchecked")
                        .disabled(true),
                )
                .child(
                    Radio::new("radio-disabled-checked")
                        .label("Checked")
                        .checked(true)
                        .disabled(true),
                ),
        )
        .child(div().pt(px(8.0)).child(caption("Controlled")))
        .child(demo)
}
