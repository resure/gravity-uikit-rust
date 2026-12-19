use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    ButtonSize, ClipboardButton, ClipboardIcon, ClipboardIconPosition, CopyToClipboardStatus, Icon,
    IconName,
};

use super::{ExampleInfo, indicator_story_item, indicator_story_row};

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "with-custom-icon-position",
        title: "With Custom Icon Position",
    },
];

const STORY_TEXT: &str = "Clipboard text from `<ClipboardButton/>`";

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    match id {
        "default" => default_button(rtl),
        "size" => button_sizes(rtl),
        "with-custom-icon-position" => icon_positions(rtl),
        _ => unreachable!(),
    }
}

fn default_button(rtl: bool) -> gpui::Div {
    indicator_story_row(rtl)
        .child(ClipboardButton::new("clipboard-story-default", STORY_TEXT).automatic_feedback())
}

fn button_sizes(rtl: bool) -> gpui::Div {
    indicator_story_row(rtl).children(
        [
            ("xs", ButtonSize::Xs),
            ("s", ButtonSize::S),
            ("m", ButtonSize::M),
            ("l", ButtonSize::L),
            ("xl", ButtonSize::Xl),
        ]
        .map(|(name, size)| {
            let button = ClipboardButton::new(format!("clipboard-story-{name}"), STORY_TEXT)
                .automatic_feedback()
                .size(size);
            indicator_story_item(format!("Size {name}"), button, rtl)
        }),
    )
}

fn icon_positions(rtl: bool) -> gpui::Div {
    let labeled = |key: &str| {
        ClipboardButton::new(format!("clipboard-story-{key}"), STORY_TEXT)
            .automatic_feedback()
            .size(ButtonSize::Xs)
            .label("Copy")
    };
    indicator_story_row(rtl)
        .child(indicator_story_item("start", labeled("start"), rtl))
        .child(indicator_story_item(
            "end",
            labeled("end").icon_position(ClipboardIconPosition::End),
            rtl,
        ))
        .child(indicator_story_item(
            "custom",
            labeled("custom").icon(Icon::new(IconName::Gear).size_16()),
            rtl,
        ))
}

const DEMO_TEXT: &str = "Clipboard text from Gravity UI";

fn copy_button(id: impl Into<gpui::SharedString>) -> ClipboardButton {
    ClipboardButton::new(id, DEMO_TEXT).automatic_feedback()
}

fn sample(label: &str, child: impl IntoElement) -> impl IntoElement {
    v_flex()
        .items_start()
        .gap(px(8.0))
        .child(Text::new(label.to_owned()).variant(TextVariant::Body1))
        .child(child)
}

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    v_flex()
        .gap(px(24.0))
        .items_start()
        .child(sample("Default", copy_button("clipboard-default")))
        .child(
            h_flex().gap(px(20.0)).items_start().children(
                [
                    (ButtonSize::Xs, "xs"),
                    (ButtonSize::S, "s"),
                    (ButtonSize::M, "m"),
                    (ButtonSize::L, "l"),
                    (ButtonSize::Xl, "xl"),
                ]
                .map(|(size, label)| {
                    sample(
                        label,
                        copy_button(format!("clipboard-size-{label}")).size(size),
                    )
                }),
            ),
        )
        .child(
            h_flex()
                .gap(px(20.0))
                .items_start()
                .child(sample(
                    "Start",
                    copy_button("clipboard-start")
                        .label("Copy")
                        .size(ButtonSize::Xs),
                ))
                .child(sample(
                    "End",
                    copy_button("clipboard-end")
                        .label("Copy")
                        .icon_position(ClipboardIconPosition::End)
                        .size(ButtonSize::Xs),
                ))
                .child(sample(
                    "Custom",
                    copy_button("clipboard-custom")
                        .label("Copy")
                        .icon(IconName::Gear)
                        .size(ButtonSize::Xs),
                )),
        )
        .child(
            h_flex().gap(px(20.0)).items_start().children(
                [
                    CopyToClipboardStatus::Pending,
                    CopyToClipboardStatus::Success,
                    CopyToClipboardStatus::Error,
                ]
                .map(|status| sample(status.name(), ClipboardIcon::new(status).size(px(16.0)))),
            ),
        )
        .child(
            h_flex()
                .gap(px(12.0))
                .child(
                    copy_button("clipboard-disabled")
                        .label("Disabled")
                        .disabled(true),
                )
                .child(
                    copy_button("clipboard-no-tooltip")
                        .label("No tooltip")
                        .has_tooltip(false),
                ),
        )
}
