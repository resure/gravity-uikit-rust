//! Gallery section: Radio.
//!
//! Mirrors the Gravity UI Storybook "Radio" stories: sizes, checked/disabled states and a live
//! controlled example.

use gpui::{App, Context, Div, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;
use gravity_uikit::{Radio, RadioSize, Text, TextColor, TextVariant};

use super::{ExampleInfo, indicator_story_item, indicator_story_row};

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "checked",
        title: "Checked",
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
        id: "showcase-story",
        title: "Showcase",
    },
];

pub fn example(id: &'static str, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let row = indicator_story_row(rtl);
    match id {
        "default" => row.child(default()),
        "checked" => row.child(checked()),
        "size" => size(row),
        "disabled" => row.children(disabled()),
        "showcase-story" => showcase(rtl),
        _ => unreachable!(),
    }
}

fn default() -> Radio {
    Radio::new("default").label("Label").default_checked(false)
}

fn checked() -> Radio {
    Radio::new("checked").label("Label").checked(true)
}

fn size(row: Div) -> Div {
    row.items_center()
        .gap(spacing::X4)
        .children(RadioSize::ALL.map(|size| {
            Radio::new(size.name())
                .label(format!("Size {}", size.name()))
                .size(size)
                .default_checked(false)
        }))
}

fn disabled() -> [Radio; 2] {
    [
        Radio::new("disabled-unchecked")
            .label("Unchecked")
            .disabled(true),
        Radio::new("disabled-checked")
            .label("Checked")
            .checked(true)
            .disabled(true),
    ]
}

fn showcase(rtl: bool) -> gpui::Div {
    let size_rows = RadioSize::ALL.map(|size| {
        let radios = ["first", "second"].map(|index| {
            Radio::new(format!("{}-{index}", size.name()))
                .label(format!("size {}", size.name()))
                .accessibility_label(format!("size {}, {index} option", size.name()))
                .size(size)
                .default_checked(false)
        });
        h_flex()
            .when(rtl, |row| row.flex_row_reverse())
            .gap(if size == RadioSize::Xl {
                spacing::X4
            } else {
                spacing::X8
            })
            .children(radios)
    });
    let states = |controlled: bool| {
        let prefix = if controlled {
            "controlled"
        } else {
            "uncontrolled"
        };
        [("checked", true), ("unchecked", false)].map(|(label, checked)| {
            let radio = Radio::new(format!("{prefix}-{label}"))
                .label(label)
                .accessibility_label(format!("{prefix} {label}"));
            if controlled {
                radio.checked(checked)
            } else {
                radio.default_checked(checked)
            }
        })
    };
    let column = || {
        v_flex()
            .when_else(rtl, |item| item.items_end(), |item| item.items_start())
            .gap(px(13.0))
    };

    indicator_story_row(rtl)
        .child(indicator_story_item("Size", column().children(size_rows), rtl).gap(px(13.0)))
        .child(indicator_story_item("Disabled", column().children(disabled()), rtl).gap(px(13.0)))
        .child(
            indicator_story_item("Uncontrolled", column().children(states(false)), rtl)
                .gap(px(13.0)),
        )
        .child(
            indicator_story_item("Controlled", column().children(states(true)), rtl).gap(px(13.0)),
        )
}

struct RadioDemo {
    checked: bool,
}

impl Render for RadioDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = gravity_uikit::theme::direction(cx).is_rtl();
        let selected_demo = cx.entity();
        let other_demo = selected_demo.clone();
        h_flex()
            .when(rtl, |row| row.flex_row_reverse())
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
fn size_row(size: RadioSize, rtl: bool) -> impl IntoElement {
    h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .items_center()
        .gap(px(24.0))
        .child(
            Radio::new(format!("radio-unchecked-{}", size.name()))
                .label(format!("Size {}", size.name()))
                .accessibility_label(format!("Size {}, first option", size.name()))
                .default_checked(false)
                .size(size),
        )
        .child(
            Radio::new(format!("radio-checked-{}", size.name()))
                .label(format!("Size {}", size.name()))
                .accessibility_label(format!("Size {}, second option", size.name()))
                .size(size)
                .checked(true),
        )
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let demo = window.use_keyed_state("section-radio", cx, |_, _| RadioDemo { checked: true });

    v_flex()
        .gap(px(20.0))
        .child(caption("Size"))
        .child(size_row(RadioSize::M, rtl))
        .child(size_row(RadioSize::L, rtl))
        .child(size_row(RadioSize::Xl, rtl))
        .child(div().pt(px(8.0)).child(caption("Disabled")))
        .child(
            h_flex()
                .when(rtl, |row| row.flex_row_reverse())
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
