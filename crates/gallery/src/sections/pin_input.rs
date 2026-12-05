//! Gallery section: PinInput.
//!
//! Mirrors the Gravity UI Storybook "PinInput" showcase: sizes, lengths, numeric/alphanumeric
//! types, masking, placeholders, initial values, disabled/error states, responsive mode and a
//! live read-out of the cells.

use gpui::{App, Context, Div, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    PinInput, PinInputType, Text, TextColor, TextInputSize, TextVariant, v_flex,
};

fn caption(text: impl Into<gpui::SharedString>) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Caption2)
        .color(TextColor::Secondary)
}

fn block(label: &'static str, control: impl IntoElement) -> Div {
    v_flex()
        .gap(px(4.0))
        .child(caption(label))
        .child(control)
}

fn heading(title: &'static str) -> impl IntoElement {
    div().pt(px(4.0)).child(
        Text::new(title)
            .variant(TextVariant::Subheader1)
            .color(TextColor::Secondary),
    )
}

struct PinInputDemo {
    sizes: [String; 5],
    lengths: [String; 3],
    alpha: String,
    masked: String,
    error: String,
    complete: String,
    changes: usize,
}

impl PinInputDemo {
    fn new() -> Self {
        Self {
            sizes: [
                String::new(),
                String::from("1"),
                String::from("12"),
                String::from("123"),
                String::from("1234"),
            ],
            lengths: [String::new(), String::new(), String::new()],
            alpha: String::new(),
            masked: String::from("1234"),
            error: String::new(),
            complete: "—".to_string(),
            changes: 0,
        }
    }
}

impl Render for PinInputDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sizes = v_flex().gap(px(12.0));
        for (index, size) in TextInputSize::ALL.into_iter().enumerate() {
            let value = self.sizes[index].clone();
            let control = PinInput::new(format!("size-{}", size.name()))
                .size(size)
                .value_text(value)
                .placeholder("0")
                .on_change(cx.listener(move |this, values: &Vec<String>, _window, cx| {
                    this.sizes[index] = values.concat();
                    cx.notify();
                }));
            sizes = sizes.child(block(size.name(), control));
        }

        let mut lengths = v_flex().gap(px(12.0));
        for (index, length) in [4usize, 5, 6].into_iter().enumerate() {
            let value = self.lengths[index].clone();
            let control = PinInput::new(format!("length-{length}"))
                .length(length)
                .value_text(value)
                .on_change(cx.listener(move |this, values: &Vec<String>, _window, cx| {
                    this.lengths[index] = values.concat();
                    cx.notify();
                }));
            lengths = lengths.child(block(
                match length {
                    4 => "length = 4",
                    5 => "length = 5",
                    _ => "length = 6",
                },
                control,
            ));
        }

        let alpha_value = self.alpha.clone();
        let alpha = PinInput::new("alpha")
            .input_type(PinInputType::Alphanumeric)
            .length(6)
            .value_text(alpha_value)
            .placeholder("A")
            .on_change(cx.listener(|this, values: &Vec<String>, _window, cx| {
                this.alpha = values.concat();
                cx.notify();
            }));
        let masked_value = self.masked.clone();
        let masked = PinInput::new("masked")
            .mask(true)
            .value_text(masked_value)
            .on_change(cx.listener(|this, values: &Vec<String>, _window, cx| {
                this.masked = values.concat();
                cx.notify();
            }));
        let disabled = PinInput::new("disabled")
            .value_text("1234")
            .disabled(true);
        let error_value = self.error.clone();
        let error = PinInput::new("error")
            .value_text(error_value)
            .error("Invalid code")
            .on_change(cx.listener(|this, values: &Vec<String>, _window, cx| {
                this.error = values.concat();
                cx.notify();
            }));
        let responsive = PinInput::new("responsive")
            .responsive(true)
            .value_text(self.error.clone());
        let with_hint = PinInput::new("with-hint")
            .hint("Additional")
            .placeholder("•");

        h_flex()
            .flex_wrap()
            .items_start()
            .gap(px(40.0))
            .child(
                v_flex()
                    .gap(px(16.0))
                    .w(px(300.0))
                    .child(heading("Sizes"))
                    .child(sizes)
                    .child(heading("Lengths"))
                    .child(lengths),
            )
            .child(
                v_flex()
                    .gap(px(16.0))
                    .w(px(300.0))
                    .child(heading("Types & mask"))
                    .child(block("alphanumeric, length 6", alpha))
                    .child(block("mask", masked))
                    .child(block("disabled", disabled))
                    .child(block("error", error)),
            )
            .child(
                v_flex()
                    .gap(px(16.0))
                    .w(px(300.0))
                    .child(heading("Content"))
                    .child(block("hint + placeholder", with_hint))
                    .child(block("responsive", responsive))
                    .child(
                        Text::new(format!(
                            "on_change calls: {} · on_complete → {}",
                            self.changes, self.complete
                        ))
                        .variant(TextVariant::Body1)
                        .color(TextColor::Secondary),
                    ),
            )
    }
}

/// Renders the section content (the gallery wraps it with the section header).
pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    gravity_uikit::components::text_input::init(cx);
    window.use_keyed_state("section-pin_input", cx, |_, _cx| PinInputDemo::new())
}
