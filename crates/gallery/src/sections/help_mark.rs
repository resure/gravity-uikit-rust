//! Gallery section: HelpMark.
//!
//! Mirrors the Gravity UI Storybook "HelpMark" stories: sizes, inside text and next to controls.
//!
//! The explanation is rendered as GPUI's native tooltip (see the component docs), so it only
//! appears on hover and is not part of the static gallery screenshot.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Button, ButtonView, HelpMark, HelpMarkSize};

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let mut sizes = h_flex().items_center().gap(px(28.0));
    for size in HelpMarkSize::ALL {
        sizes = sizes.child(
            v_flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    HelpMark::new(
                        format!("help-mark-{}", size.name()),
                        "How long the data is kept, in days.",
                    )
                    .size(size),
                )
                .child(
                    Text::new(size.name())
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Secondary),
                ),
        );
    }

    let inside_text = v_flex()
        .gap(px(12.0))
        .child(
            h_flex()
                .items_center()
                .gap(px(6.0))
                .child(Text::new("Retention period").variant(TextVariant::Body1))
                .child(HelpMark::new(
                    "help-mark-inline",
                    "How long the data is kept, in days.",
                ))
                .child(
                    Text::new("(hover the mark)")
                        .variant(TextVariant::Body1)
                        .color(TextColor::Secondary),
                ),
        )
        .child(
            h_flex()
                .items_center()
                .gap(px(6.0))
                .child(Text::new("Body 2 text").variant(TextVariant::Body2))
                .child(
                    HelpMark::new("help-mark-body-2", "Explains the value next to it.")
                        .size(HelpMarkSize::S),
                ),
        );

    let with_controls = h_flex()
        .items_center()
        .gap(px(12.0))
        .child(
            Button::new("help-mark-button")
                .label("Button")
                .view(ButtonView::Normal),
        )
        .child(HelpMark::new(
            "help-mark-with-button",
            "A short explanation of the button.",
        ));

    v_flex()
        .gap(px(24.0))
        .child(group("Size", sizes))
        .child(group("Inside text", inside_text))
        .child(group("With controls", with_controls))
}
