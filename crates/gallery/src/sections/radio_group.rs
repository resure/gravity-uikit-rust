//! Gallery section: RadioGroup.
//!
//! Mirrors the Gravity UI Storybook "RadioGroup" stories: sizes, directions, disabled state and a
//! live controlled group.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    RadioGroup, RadioGroupDirection, RadioGroupOption, RadioSize, Text, TextColor, TextVariant,
};

/// A controlled radio group demonstrating the `value` + `on_change` loop.
struct RadioGroupDemo {
    value: SharedString,
}

impl RadioGroupDemo {
    fn new() -> Self {
        Self {
            value: "value-1".into(),
        }
    }

    fn options() -> Vec<RadioGroupOption> {
        vec![
            RadioGroupOption::new("value-1", "Value 1"),
            RadioGroupOption::new("value-2", "Value 2"),
            RadioGroupOption::new("value-3", "Value 3").disabled(true),
        ]
    }
}

impl Render for RadioGroupDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let demo = cx.entity();
        RadioGroup::new("controlled-radio-group")
            .options(Self::options())
            .value(self.value.clone())
            .on_change(move |value, _window, cx| {
                demo.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                });
            })
    }
}

fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

fn options() -> Vec<RadioGroupOption> {
    vec![
        RadioGroupOption::new("value-1", "Value 1"),
        RadioGroupOption::new("value-2", "Value 2"),
        RadioGroupOption::new("value-3", "Value 3").disabled(true),
    ]
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-radio-group", cx, |_, _| {
        RadioGroupDemo::new()
    });

    // One size line per Gravity "Size" story.
    let mut sizes = v_flex().gap(px(16.0));
    for (size, name) in [
        (RadioSize::M, "Size m"),
        (RadioSize::L, "Size l"),
        (RadioSize::Xl, "Size xl"),
    ] {
        sizes = sizes.child(
            h_flex()
                .items_center()
                .gap(px(24.0))
                .child(caption(name))
                .child(
                    RadioGroup::new(format!("radio-group-size-{}", size.name()))
                        .options(options())
                        .value("value-1")
                        .size(size),
                ),
        );
    }

    let directions = h_flex()
        .items_start()
        .gap(px(32.0))
        .child(
            v_flex()
                .gap(px(8.0))
                .child(caption("Horizontal"))
                .child(
                    RadioGroup::new("radio-group-horizontal")
                        .options(options())
                        .value("value-1"),
                ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(caption("Vertical"))
                .child(
                    RadioGroup::new("radio-group-vertical")
                        .options(options())
                        .value("value-1")
                        .direction(RadioGroupDirection::Vertical),
                ),
        );

    v_flex()
        .gap(px(20.0))
        .child(caption("Size"))
        .child(sizes)
        .child(div().pt(px(8.0)).child(caption("Direction")))
        .child(directions)
        .child(div().pt(px(8.0)).child(caption("Disabled")))
        .child(
            RadioGroup::new("radio-group-disabled")
                .options(options())
                .value("value-1")
                .disabled(true),
        )
        .child(div().pt(px(8.0)).child(caption("Controlled")))
        .child(demo)
}
