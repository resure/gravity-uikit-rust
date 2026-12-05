//! Gallery section: Slider.
//!
//! Mirrors the Gravity UI Storybook "Slider" showcase: sizes, tooltip modes, formatted values,
//! disabled/error states, marks (numeric, explicit, none), `startPoint`, `inverted` and range
//! sliders. Every slider is live-editable.

use gpui::{App, Context, Div, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Slider, SliderMarks, SliderSize, SliderTooltipDisplay, SliderValue, Text, TextColor,
    TextVariant, v_flex,
};

fn caption(text: impl Into<gpui::SharedString>) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Caption2)
        .color(TextColor::Secondary)
}

fn block(label: &'static str, slider: impl IntoElement) -> Div {
    v_flex()
        .gap(px(4.0))
        .child(caption(label))
        .child(div().w(px(300.0)).child(slider))
}

fn heading(title: &'static str) -> impl IntoElement {
    div().pt(px(4.0)).child(
        Text::new(title)
            .variant(TextVariant::Subheader1)
            .color(TextColor::Secondary),
    )
}

struct SliderDemo {
    sizes: [f32; 4],
    range_sizes: [(f32, f32); 4],
    tooltip: f32,
    formatted: f32,
    error: f32,
    start_point: f32,
    inverted: f32,
    marks_all: f32,
    marks_selected: f32,
    unbounded: f32,
}

impl SliderDemo {
    fn new() -> Self {
        Self {
            sizes: [20.0, 30.0, 40.0, 50.0],
            range_sizes: [(20.0, 60.0), (30.0, 70.0), (10.0, 80.0), (40.0, 90.0)],
            tooltip: 20.0,
            formatted: 20.0,
            error: 20.0,
            start_point: 60.0,
            inverted: 30.0,
            marks_all: 55.0,
            marks_selected: 55.0,
            unbounded: 30.0,
        }
    }
}

impl Render for SliderDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sizes = v_flex().gap(px(12.0));
        for (index, size) in SliderSize::ALL.into_iter().enumerate() {
            let slider = Slider::new(format!("size-{}", size.name()))
                .size(size)
                .value(self.sizes[index])
                .on_change(cx.listener(move |this, value: &SliderValue, _window, cx| {
                    this.sizes[index] = value.end();
                    cx.notify();
                }));
            sizes = sizes.child(block(size.name(), slider));
        }

        let mut ranges = v_flex().gap(px(12.0));
        for (index, size) in SliderSize::ALL.into_iter().enumerate() {
            let (start, end) = self.range_sizes[index];
            let slider = Slider::new(format!("range-{}", size.name()))
                .size(size)
                .value(SliderValue::Range(start, end))
                .on_change(cx.listener(move |this, value: &SliderValue, _window, cx| {
                    this.range_sizes[index] = (value.start(), value.end());
                    cx.notify();
                }));
            ranges = ranges.child(block(size.name(), slider));
        }

        let tooltip_on = Slider::new("tooltip-on")
            .value(self.tooltip)
            .tooltip_display(SliderTooltipDisplay::On)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.tooltip = value.end();
                cx.notify();
            }));
        let tooltip_auto = Slider::new("tooltip-auto")
            .value(self.tooltip)
            .tooltip_display(SliderTooltipDisplay::Auto);
        let formatted = Slider::new("tooltip-formatted")
            .value(self.formatted)
            .tooltip_display(SliderTooltipDisplay::On)
            .tooltip_format(|value| format!("Value: {value}%"))
            .mark_format(|value| format!("{value}%"))
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.formatted = value.end();
                cx.notify();
            }));
        let error = Slider::new("error")
            .value(self.error)
            .error("Error description")
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.error = value.end();
                cx.notify();
            }));
        let disabled = Slider::new("disabled").value(30.0).disabled(true);
        let marks_all = Slider::new("marks-all")
            .value(self.marks_all)
            .marks(11)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.marks_all = value.end();
                cx.notify();
            }));
        let marks_selected = Slider::new("marks-selected")
            .value(self.marks_selected)
            .marks([10.0f32, 20.0, 50.0, 55.0, 65.0, 80.0])
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.marks_selected = value.end();
                cx.notify();
            }));
        let no_marks = Slider::new("no-marks")
            .value(self.unbounded)
            .marks(SliderMarks::Number(0));
        let start_point = Slider::new("start-point")
            .value(self.start_point)
            .start_point(20.0)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.start_point = value.end();
                cx.notify();
            }));
        let inverted = Slider::new("inverted")
            .value(self.inverted)
            .inverted(true)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.inverted = value.end();
                cx.notify();
            }));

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
                    .child(heading("Range sizes"))
                    .child(ranges),
            )
            .child(
                v_flex()
                    .gap(px(16.0))
                    .w(px(300.0))
                    .child(heading("Tooltip"))
                    .child(block("tooltip: on", tooltip_on))
                    .child(block("tooltip: auto (drag)", tooltip_auto))
                    .child(block("tooltip + formatted marks", formatted))
                    .child(block("disabled", disabled))
                    .child(block("error", error)),
            )
            .child(
                v_flex()
                    .gap(px(16.0))
                    .w(px(300.0))
                    .child(heading("Marks & track"))
                    .child(block("marks: 11", marks_all))
                    .child(block("marks: explicit values", marks_selected))
                    .child(block("no marks", no_marks))
                    .child(block("startPoint = 20", start_point))
                    .child(block("inverted", inverted)),
            )
    }
}

/// Renders the section content (the gallery wraps it with the section header).
pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-slider", cx, |_, _cx| SliderDemo::new())
}
