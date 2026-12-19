//! Gallery section: Switch.
//!
//! Mirrors the Gravity UI Storybook "Switch" stories: sizes, checked/disabled states, labels,
//! loading and a live controlled example.

use gpui::{App, Context, Div, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{Switch, SwitchSize, Text, TextColor, TextVariant};

use super::{ExampleInfo, indicator_story_row};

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
        id: "loading",
        title: "Loading",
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

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let row = indicator_story_row(rtl);
    match id {
        "default" => row.child(default()),
        "checked" => row.child(checked()),
        "size" => size(row),
        "loading" => loading(row),
        "disabled" => disabled(row),
        "showcase-story" => showcase(row, rtl),
        _ => unreachable!(),
    }
}

fn default() -> Switch {
    Switch::new("default").label("Label")
}

fn checked() -> Switch {
    Switch::new("checked").checked(true).label("Label")
}

fn size(row: Div) -> Div {
    row.children(SwitchSize::ALL.map(|size| {
        Switch::new(format!("size-{}", size.name()))
            .label(format!("Size {}", size.name()))
            .size(size)
    }))
}

fn loading(row: Div) -> Div {
    row.children(
        [("loading-off", false), ("loading-on", true)].map(|(id, checked)| {
            Switch::new(id)
                .label("Loading...")
                .size(SwitchSize::L)
                .loading(true)
                .checked(checked)
        }),
    )
}

fn disabled(row: Div) -> Div {
    row.children(
        [("Unchecked", false), ("Checked", true)].map(|(label, checked)| {
            Switch::new(label)
                .label(label)
                .disabled(true)
                .checked(checked)
        }),
    )
}

fn story_row(rtl: bool) -> Div {
    h_flex()
        .items_start()
        .when(rtl, |row| row.flex_row_reverse())
}

fn showcase_item(title: &'static str, content: Div, rtl: bool) -> Div {
    v_flex()
        .flex_shrink_0()
        .when(rtl, |item| item.items_end())
        .child(Text::new(title).variant(TextVariant::Subheader3))
        .child(content.min_h(px(24.0)).my(px(13.0)))
}

fn showcase(row: Div, rtl: bool) -> Div {
    let item_row = || story_row(rtl).gap(spacing::X4);
    row.child(showcase_item(
        "default",
        item_row().child(Switch::new("showcase-default").accessibility_label("Default")),
        rtl,
    ))
    .child(showcase_item(
        "sizes",
        item_row()
            .items_center()
            .children(SwitchSize::ALL.map(|size| {
                story_row(rtl)
                    .items_center()
                    .gap(px(3.25))
                    .child(Text::new(format!("{}:", size.name())))
                    .child(
                        Switch::new(format!("showcase-size-{}", size.name()))
                            .accessibility_label(format!("Size {}", size.name()))
                            .size(size),
                    )
            })),
        rtl,
    ))
    .child(showcase_item(
        "disabled",
        item_row().children([("Disabled checked", true), ("Disabled", false)].map(
            |(label, checked)| {
                Switch::new(label)
                    .label(label)
                    .checked(checked)
                    .disabled(true)
            },
        )),
        rtl,
    ))
    .child(showcase_item(
        "with label",
        item_row().items_center().children(
            [
                ("label-s", "Label s", SwitchSize::S),
                ("label-m", "Label m", SwitchSize::M),
                ("label-l", "Label l", SwitchSize::L),
            ]
            .map(|(id, label, size)| Switch::new(id).label(label).size(size)),
        ),
        rtl,
    ))
    .child(showcase_item(
        "controlled",
        item_row()
            .items_center()
            .child(
                Switch::new("controlled-on")
                    .label("Controlled checked")
                    .checked(true),
            )
            .child(
                Switch::new("controlled-off")
                    .label("Controlled unchecked")
                    .checked(false)
                    .size(SwitchSize::L),
            ),
        rtl,
    ))
}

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
    let demo = window.use_keyed_state("section-switch", cx, |_, _| SwitchDemo { checked: true });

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
