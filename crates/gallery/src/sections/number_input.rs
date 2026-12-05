//! Gallery section: NumberInput.
//!
//! Mirrors the Gravity UI Storybook "NumberInput" showcase: sizes, views, states (disabled,
//! read-only, error), text hints, min/max, step + shift multiplier, decimal values, hidden
//! controls and a live value read-out.

use gpui::{App, Context, Div, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    NumberInput, Text, TextColor, TextInputSize, TextInputView, TextVariant, v_flex,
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
        .child(div().w(px(300.0)).child(control))
}

fn heading(title: &'static str) -> impl IntoElement {
    div().pt(px(4.0)).child(
        Text::new(title)
            .variant(TextVariant::Subheader1)
            .color(TextColor::Secondary),
    )
}

struct NumberInputDemo {
    sizes: [Option<f64>; 5],
    live: Option<f64>,
    stepped: Option<f64>,
    bounded: Option<f64>,
    decimal: Option<f64>,
    last_change: String,
    complete: String,
}

impl NumberInputDemo {
    fn new() -> Self {
        Self {
            sizes: [
                Some(1.0),
                Some(12.0),
                Some(123.0),
                Some(1234.0),
                Some(12_345.0),
            ],
            live: Some(42.0),
            stepped: Some(10.0),
            bounded: Some(50.0),
            decimal: Some(1.5),
            last_change: "—".to_string(),
            complete: "—".to_string(),
        }
    }
}

impl Render for NumberInputDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sizes = v_flex().gap(px(12.0));
        for (index, size) in TextInputSize::ALL.into_iter().enumerate() {
            let control = NumberInput::new(format!("size-{}", size.name()))
                .size(size)
                .value(self.sizes[index])
                .on_change(cx.listener(move |this, value: &Option<f64>, _window, cx| {
                    this.sizes[index] = *value;
                    cx.notify();
                }));
            sizes = sizes.child(block(size.name(), control));
        }

        let live = NumberInput::new("live")
            .value(self.live)
            .placeholder("type a number…")
            .on_change(cx.listener(|this, value: &Option<f64>, _window, cx| {
                this.live = *value;
                this.last_change = format!("{value:?}");
                cx.notify();
            }))
            .on_submit(cx.listener(|this, value: &Option<f64>, _window, cx| {
                this.complete = format!("{value:?}");
                cx.notify();
            }));

        let stepped = NumberInput::new("stepped")
            .value(self.stepped)
            .min(0.0)
            .max(100.0)
            .step(5.0)
            .shift_multiplier(10.0)
            .on_change(cx.listener(|this, value: &Option<f64>, _window, cx| {
                this.stepped = *value;
                cx.notify();
            }));
        let bounded = NumberInput::new("bounded")
            .value(self.bounded)
            .min(0.0)
            .max(100.0)
            .on_change(cx.listener(|this, value: &Option<f64>, _window, cx| {
                this.bounded = *value;
                cx.notify();
            }));
        let decimal = NumberInput::new("decimal")
            .value(self.decimal)
            .allow_decimal(true)
            .step(0.5)
            .min(0.0)
            .max(10.0)
            .on_change(cx.listener(|this, value: &Option<f64>, _window, cx| {
                this.decimal = *value;
                cx.notify();
            }));
        let error = NumberInput::new("error")
            .value(Some(5.0))
            .error("Value is out of range");
        let disabled = NumberInput::new("disabled").value(Some(7.0)).disabled(true);
        let readonly = NumberInput::new("readonly")
            .value(Some(3.0))
            .read_only(true);
        let hidden_controls = NumberInput::new("hidden-controls")
            .value(Some(4.0))
            .hidden_controls(true);
        let clear_view = NumberInput::new("clear-view")
            .value(Some(8.0))
            .view(TextInputView::Clear);
        let labelled = NumberInput::new("labelled")
            .value(Some(10.0))
            .label("Count:")
            .hint("Additional");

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
                    .child(heading("States"))
                    .child(block("error", error))
                    .child(block("disabled", disabled))
                    .child(block("read only", readonly)),
            )
            .child(
                v_flex()
                    .gap(px(16.0))
                    .w(px(300.0))
                    .child(heading("Editing"))
                    .child(block("live value", live))
                    .child(
                        Text::new(format!(
                            "on_change → {} · Enter → {}",
                            self.last_change, self.complete
                        ))
                        .variant(TextVariant::Body1)
                        .color(TextColor::Secondary),
                    )
                    .child(block("step = 5, min 0, max 100", stepped))
                    .child(block("min 0 / max 100", bounded))
                    .child(block("decimal step 0.5", decimal)),
            )
            .child(
                v_flex()
                    .gap(px(16.0))
                    .w(px(300.0))
                    .child(heading("Content"))
                    .child(block("hidden controls", hidden_controls))
                    .child(block("view: clear", clear_view))
                    .child(block("label + hint", labelled)),
            )
    }
}

/// Renders the section content (the gallery wraps it with the section header).
pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    gravity_uikit::components::text_input::init(cx);
    window.use_keyed_state("section-number_input", cx, |_, _cx| NumberInputDemo::new())
}
