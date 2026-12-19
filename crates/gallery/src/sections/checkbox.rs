//! Gallery section: Checkbox.
//!
//! Mirrors the Gravity UI Storybook "Checkbox" stories: the three sizes in unchecked/checked/
//! indeterminate states, the disabled states and a live controlled example.

use gpui::{App, Context, Div, IntoElement, Pixels, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{Checkbox, CheckboxSize, Text, TextColor, TextVariant};

use super::ExampleInfo;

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
        id: "indeterminate",
        title: "Indeterminate",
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

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let row = inline_row(rtl).w_full();
    match id {
        "default" => row.child(default()),
        "checked" => row.child(checked()),
        "indeterminate" => row.child(indeterminate()),
        "size" => size(row),
        "disabled" => disabled(row),
        "showcase-story" => showcase(row, rtl, cx),
        _ => unreachable!(),
    }
}

fn default() -> Checkbox {
    Checkbox::new("default").label("Label")
}

fn checked() -> Checkbox {
    Checkbox::new("checked").label("Label").checked(true)
}

fn indeterminate() -> Checkbox {
    Checkbox::new("indeterminate")
        .label("Label")
        .indeterminate(true)
}

fn size(row: Div) -> Div {
    row.items_center()
        .gap(spacing::X4)
        .children(CheckboxSize::ALL.map(|size| {
            Checkbox::new(size.name())
                .label(format!("Size {}", size.name()))
                .size(size)
        }))
}

fn disabled(row: Div) -> Div {
    row.flex_wrap()
        .gap(spacing::X6)
        .children(["Unchecked", "Checked", "Indeterminate"].map(|label| {
            Checkbox::new(label)
                .label(label)
                .checked(label == "Checked")
                .indeterminate(label == "Indeterminate")
                .disabled(true)
        }))
}

fn inline_row(rtl: bool) -> Div {
    h_flex().when(rtl, |row| row.flex_row_reverse())
}

fn showcase(row: Div, rtl: bool, cx: &App) -> Div {
    let margin = cx.theme().typography.body_1.font_size;
    let disabled = ["unchecked", "indeterminate", "checked"].map(|label| {
        Checkbox::new(format!("disabled-{label}"))
            .label(label)
            .checked(label == "checked")
            .indeterminate(label == "indeterminate")
            .disabled(true)
    });
    let controlled = [
        Checkbox::new("controlled-off")
            .label("unchecked")
            .checked(false),
        Checkbox::new("controlled-mixed")
            .label("indeterminate")
            .indeterminate(true),
        Checkbox::new("controlled-on")
            .label("checked")
            .checked(true),
    ];
    row.flex_wrap()
        .items_start()
        .gap(spacing::X6)
        .child(
            showcase_column("Size", margin, rtl).children(CheckboxSize::ALL.map(|size| {
                inline_row(rtl)
                    .gap(if size == CheckboxSize::Xl {
                        spacing::X4
                    } else {
                        spacing::X8
                    })
                    .children(checkbox_sizes(size))
            })),
        )
        .child(showcase_column("Disabled", margin, rtl).children(disabled))
        .child(
            showcase_column("Uncontrolled", margin, rtl)
                .child(Checkbox::new("uncontrolled-off").label("unchecked"))
                .child(
                    Checkbox::new("uncontrolled-on")
                        .default_checked(true)
                        .label("checked"),
                ),
        )
        .child(showcase_column("Controlled", margin, rtl).children(controlled))
}

fn showcase_column(title: &'static str, margin: Pixels, rtl: bool) -> Div {
    v_flex()
        .when_else(rtl, |col| col.items_end(), |col| col.items_start())
        .gap(margin)
        .pb(margin)
        .flex_shrink_0()
        .child(Text::new(title).variant(TextVariant::Subheader3))
}

fn checkbox_sizes(size: CheckboxSize) -> [Checkbox; 3] {
    let label = format!("size {}", size.name());
    [
        Checkbox::new(format!("{}-unchecked", size.name()))
            .label(label.clone())
            .size(size),
        Checkbox::new(format!("{}-checked", size.name()))
            .label(label.clone())
            .size(size)
            .checked(true),
        Checkbox::new(format!("{}-indeterminate", size.name()))
            .label(label)
            .size(size)
            .indeterminate(true),
    ]
}

/// A controlled checkbox, demonstrating the `checked` + `on_change` loop.
struct CheckboxDemo {
    checked: bool,
    mixed_checked: Option<bool>,
}

impl CheckboxDemo {
    fn new() -> Self {
        Self {
            checked: true,
            mixed_checked: None,
        }
    }
}

impl Render for CheckboxDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let checked_demo = cx.entity();
        let indeterminate_demo = cx.entity();
        h_flex()
            .gap(px(24.0))
            .child(
                Checkbox::new("controlled-checked")
                    .label(if self.checked { "Checked" } else { "Unchecked" })
                    .checked(self.checked)
                    .on_change(move |checked, _window, cx| {
                        checked_demo.update(cx, |this, cx| {
                            this.checked = checked;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Checkbox::new("controlled-indeterminate")
                    .label("Mixed selection")
                    .checked(self.mixed_checked.unwrap_or(false))
                    .indeterminate(self.mixed_checked.is_none())
                    .on_change(move |checked, _window, cx| {
                        indeterminate_demo.update(cx, |this, cx| {
                            this.mixed_checked = Some(checked);
                            cx.notify();
                        });
                    }),
            )
    }
}

/// A left-aligned caption row.
fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

/// One size line from Gravity's "Size" story: unchecked, checked and indeterminate.
fn size_row(size: CheckboxSize) -> impl IntoElement {
    h_flex()
        .items_center()
        .gap(px(24.0))
        .child(
            Checkbox::new(format!("checkbox-unchecked-{}", size.name()))
                .label(format!("Size {}", size.name()))
                .size(size),
        )
        .child(
            Checkbox::new(format!("checkbox-checked-{}", size.name()))
                .label(format!("Size {}", size.name()))
                .size(size)
                .checked(true),
        )
        .child(
            Checkbox::new(format!("checkbox-indeterminate-{}", size.name()))
                .label(format!("Size {}", size.name()))
                .size(size)
                .indeterminate(true),
        )
}

/// One disabled line from Gravity's "Disabled" story.
fn disabled_row(size: CheckboxSize) -> impl IntoElement {
    h_flex()
        .items_center()
        .gap(px(24.0))
        .child(
            Checkbox::new(format!("checkbox-disabled-{}", size.name()))
                .label("Unchecked")
                .size(size)
                .disabled(true),
        )
        .child(
            Checkbox::new(format!("checkbox-disabled-checked-{}", size.name()))
                .label("Checked")
                .size(size)
                .checked(true)
                .disabled(true),
        )
        .child(
            Checkbox::new(format!("checkbox-disabled-indeterminate-{}", size.name()))
                .label("Indeterminate")
                .size(size)
                .indeterminate(true)
                .disabled(true),
        )
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-checkbox", cx, |_, _| CheckboxDemo::new());

    v_flex()
        .gap(px(20.0))
        .child(caption("Size"))
        .child(size_row(CheckboxSize::M))
        .child(size_row(CheckboxSize::L))
        .child(size_row(CheckboxSize::Xl))
        .child(div().pt(px(8.0)).child(caption("Disabled")))
        .child(disabled_row(CheckboxSize::M))
        .child(disabled_row(CheckboxSize::L))
        .child(disabled_row(CheckboxSize::Xl))
        .child(div().pt(px(8.0)).child(caption("Controlled")))
        .child(demo)
}
