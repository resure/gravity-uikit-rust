//! Gallery section: Checkbox.
//!
//! Mirrors the Gravity UI Storybook "Checkbox" stories: the three sizes in unchecked/checked/
//! indeterminate states, the disabled states and a live controlled example.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Checkbox, CheckboxSize, Text, TextColor, TextVariant};

/// A controlled checkbox, demonstrating the `checked` + `on_change` loop.
struct CheckboxDemo {
    checked: bool,
    indeterminate: bool,
}

impl CheckboxDemo {
    fn new() -> Self {
        Self {
            checked: true,
            indeterminate: false,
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
                    .label("Indeterminate")
                    .checked(self.indeterminate)
                    .indeterminate(self.indeterminate)
                    .on_change(move |checked, _window, cx| {
                        indeterminate_demo.update(cx, |this, cx| {
                            this.indeterminate = checked;
                            this.checked = checked;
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
