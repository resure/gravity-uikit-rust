//! Gallery section: RadioGroup.
//!
//! Mirrors the Gravity UI Storybook "RadioGroup" stories: sizes, directions, disabled state and a
//! live controlled group.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    RadioGroup, RadioGroupDirection, RadioGroupOption, RadioSize, Text, TextColor, TextVariant,
};

use super::{ExampleInfo, indicator_story_item, indicator_story_row};

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "direction",
        title: "Direction",
    },
    ExampleInfo {
        id: "showcase-story",
        title: "Showcase",
    },
];

pub fn example(id: &'static str, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let row = indicator_story_row(rtl);
    match id {
        "default" | "disabled" => row.child(horizontal_group(
            RadioSize::M,
            story_group(id, false).disabled(id == "disabled"),
        )),
        "size" => row.children(RadioSize::ALL.map(|size| {
            indicator_story_item(
                format!("Size {}", size.name()),
                horizontal_group(
                    size,
                    story_group(size.name(), false)
                        .accessibility_label(format!("Size {}", size.name())),
                ),
                rtl,
            )
        })),
        "direction" => row
            .child(indicator_story_item(
                "Horizontal",
                horizontal_group(RadioSize::M, story_group("horizontal", false)),
                rtl,
            ))
            .child(indicator_story_item(
                "Vertical",
                story_group("vertical", false).vertical(),
                rtl,
            )),
        "showcase-story" => row.children(
            [
                ("options", story_group("options", true)),
                ("options as children", story_group("children", true)),
                ("disabled", story_group("disabled", true).disabled(true)),
                (
                    "controlled",
                    story_group("controlled", true).value("Value 1"),
                ),
            ]
            .map(|(title, group)| {
                indicator_story_item(
                    title,
                    horizontal_group(RadioSize::M, group.accessibility_label(title)),
                    rtl,
                )
            }),
        ),
        _ => unreachable!(),
    }
}

fn story_group(id: &'static str, disable_last: bool) -> RadioGroup {
    RadioGroup::new(id)
        .accessibility_label(id)
        .options(vec![
            RadioGroupOption::new("Value 1", "Value 1"),
            RadioGroupOption::new("Value 2", "Value 2"),
            RadioGroupOption::new("Value 3", "Value 3").disabled(disable_last),
        ])
        .default_value("Value 1")
}

fn horizontal_group(size: RadioSize, group: RadioGroup) -> impl IntoElement {
    let offset = match size {
        RadioSize::M => 1.0,
        RadioSize::L => 3.0,
        RadioSize::Xl => 0.0,
    };
    div().py(px(offset)).child(group.size(size))
}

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
            .accessibility_label("Controlled")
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
    let demo = window.use_keyed_state("section-radio-group", cx, |_, _| RadioGroupDemo::new());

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
                        .accessibility_label(name)
                        .options(options())
                        .default_value("value-1")
                        .size(size),
                ),
        );
    }

    let directions = h_flex()
        .items_start()
        .gap(px(32.0))
        .child(
            v_flex().gap(px(8.0)).child(caption("Horizontal")).child(
                RadioGroup::new("radio-group-horizontal")
                    .accessibility_label("Horizontal")
                    .options(options())
                    .default_value("value-1"),
            ),
        )
        .child(
            v_flex()
                .min_w(px(88.0))
                .gap(px(8.0))
                .child(caption("Vertical"))
                .child(
                    div()
                        .h(RadioSize::M.control_height() * 3.0 + px(16.0))
                        .child(
                            RadioGroup::new("radio-group-vertical")
                                .accessibility_label("Vertical")
                                .options(options())
                                .default_value("value-1")
                                .direction(RadioGroupDirection::Vertical),
                        ),
                ),
        );
    let rtl = v_flex()
        .items_start()
        .gap(px(8.0))
        .child(caption("Right to left"))
        .child(
            ThemeProvider::new(cx.theme().clone())
                .id("rtl-radio-group")
                .direction(Direction::Rtl)
                .child(
                    RadioGroup::new("options")
                        .accessibility_label("Right to left")
                        .options(options())
                        .default_value("value-1"),
                ),
        );

    v_flex()
        .gap(px(20.0))
        .child(caption("Size"))
        .child(sizes)
        .child(div().pt(px(8.0)).child(caption("Direction")))
        .child(directions)
        .child(rtl)
        .child(div().pt(px(8.0)).child(caption("Disabled")))
        .child(
            RadioGroup::new("radio-group-disabled")
                .accessibility_label("Disabled")
                .options(options())
                .value("value-1")
                .disabled(true),
        )
        .child(div().pt(px(8.0)).child(caption("Controlled")))
        .child(demo)
}
