//! Gallery section: SegmentedRadioGroup.
//!
//! Mirrors the Gravity UI Storybook "SegmentedRadioGroup" stories: default, icons, all four sizes,
//! disabled, widths and a live controlled group.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    SegmentedRadioGroup, SegmentedRadioGroupOption, SegmentedRadioGroupSize,
    SegmentedRadioGroupWidth, Text, TextColor, TextVariant,
};

/// A controlled segmented group demonstrating the `value` + `on_change` loop.
struct SegmentedDemo {
    value: SharedString,
}

impl SegmentedDemo {
    fn new() -> Self {
        Self {
            value: "value-1".into(),
        }
    }
}

impl Render for SegmentedDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let demo = cx.entity();
        SegmentedRadioGroup::new("controlled-segmented")
            .options(options())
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

fn options() -> Vec<SegmentedRadioGroupOption> {
    vec![
        SegmentedRadioGroupOption::new("value-1", "Value 1"),
        SegmentedRadioGroupOption::new("value-2", "Value 2"),
        SegmentedRadioGroupOption::new("value-3", "Value 3").disabled(true),
    ]
}

fn icon_options() -> Vec<SegmentedRadioGroupOption> {
    vec![
        SegmentedRadioGroupOption::new("value-1", "Warning")
            .icon(IconName::TriangleExclamationFill),
        SegmentedRadioGroupOption::new("value-2", "Info").icon(IconName::CircleInfoFill),
    ]
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-segmented-radio-group", cx, |_, _| {
        SegmentedDemo::new()
    });

    let mut sizes = v_flex().gap(px(16.0));
    for (size, name) in [
        (SegmentedRadioGroupSize::S, "Size s"),
        (SegmentedRadioGroupSize::M, "Size m"),
        (SegmentedRadioGroupSize::L, "Size l"),
        (SegmentedRadioGroupSize::Xl, "Size xl"),
    ] {
        sizes = sizes.child(
            h_flex()
                .items_center()
                .gap(px(24.0))
                .child(caption(name))
                .child(
                    SegmentedRadioGroup::new(format!("segmented-size-{}", size.name()))
                        .options(options())
                        .value("value-1")
                        .size(size),
                ),
        );
    }

    v_flex()
        .gap(px(20.0))
        .child(caption("Default"))
        .child(
            SegmentedRadioGroup::new("segmented-default")
                .options(options())
                .value("value-1"),
        )
        .child(div().pt(px(8.0)).child(caption("Icons")))
        .child(
            SegmentedRadioGroup::new("segmented-icons")
                .options(icon_options())
                .value("value-1"),
        )
        .child(div().pt(px(8.0)).child(caption("Size")))
        .child(sizes)
        .child(div().pt(px(8.0)).child(caption("Disabled")))
        .child(
            h_flex()
                .items_center()
                .gap(px(24.0))
                .child(
                    SegmentedRadioGroup::new("segmented-disabled")
                        .options(options())
                        .value("value-1")
                        .disabled(true),
                )
                .child(
                    SegmentedRadioGroup::new("segmented-disabled-nothing-selected")
                        .options(options())
                        .disabled(true),
                ),
        )
        .child(div().pt(px(8.0)).child(caption("Width")))
        .child(
            v_flex()
                .gap(px(12.0))
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(16.0))
                        .child(caption("auto"))
                        .child(
                            div().w(px(220.0)).child(
                                SegmentedRadioGroup::new("segmented-width-auto")
                                    .options(vec![
                                        SegmentedRadioGroupOption::new("1", "auto"),
                                        SegmentedRadioGroupOption::new("2", "auto********"),
                                    ])
                                    .width(SegmentedRadioGroupWidth::Auto),
                            ),
                        ),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(16.0))
                        .child(caption("max"))
                        .child(
                            div().w(px(220.0)).child(
                                SegmentedRadioGroup::new("segmented-width-max")
                                    .options(vec![
                                        SegmentedRadioGroupOption::new("1", "max"),
                                        SegmentedRadioGroupOption::new("2", "max"),
                                    ])
                                    .width(SegmentedRadioGroupWidth::Max),
                            ),
                        ),
                ),
        )
        .child(div().pt(px(8.0)).child(caption("Controlled")))
        .child(demo)
}
