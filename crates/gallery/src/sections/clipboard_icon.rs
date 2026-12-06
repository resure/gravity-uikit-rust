use gpui::{App, IntoElement, Window, prelude::*, px};

use super::ExampleInfo;
use gravity_uikit::{ClipboardIcon, CopyToClipboardStatus, h_flex, theme::direction};

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "success",
        title: "Success",
    },
    ExampleInfo {
        id: "error",
        title: "Error",
    },
];

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let status = match id {
        "default" => CopyToClipboardStatus::Pending,
        "success" => CopyToClipboardStatus::Success,
        "error" => CopyToClipboardStatus::Error,
        _ => unreachable!(),
    };
    h_flex()
        .when(direction(cx).is_rtl(), |row| row.flex_row_reverse())
        .child(ClipboardIcon::new(status).size(px(20.0)))
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    example("default", window, cx)
}
