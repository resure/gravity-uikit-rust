//! Gallery section: FileDropZone.
//!
//! Mirrors the Gravity UI Storybook "FileDropZone" stories: default, single file, custom texts,
//! error state, disabled and accepted file types. The interactive zones are wired to GPUI's native
//! file drop (`ExternalPaths`) and native file picker; the demo prints the accepted/rejected file
//! counts under the zones.

use std::{collections::VecDeque, path::Path};

use gpui::{App, Context, Div, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Dialog, DialogInitialFocus, DroppedFiles, FileDropZone, FileRejectionReason, RejectedFile,
    h_flex,
    theme::{direction, spacing},
    v_flex,
};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "custom-texts",
        title: "Custom Texts",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "errors",
        title: "Errors",
    },
    ExampleInfo {
        id: "icons",
        title: "Icons",
    },
    ExampleInfo {
        id: "custom-layout",
        title: "Custom Layout",
    },
];

fn story_name(path: &Path) -> std::borrow::Cow<'_, str> {
    path.file_name().unwrap_or_default().to_string_lossy()
}

fn error_reason(reason: &FileRejectionReason) -> &'static str {
    match reason {
        FileRejectionReason::InvalidType => "invalid-type",
        FileRejectionReason::TooManyFiles => "too-many-files",
    }
}

fn state_example(title: &'static str, zone: FileDropZone) -> Div {
    v_flex()
        .gap(spacing::X2)
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(zone)
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    const ERROR: &str = "Unknown error has occurred";
    let alerts = window.use_keyed_state("file-drop-zone-story-alerts", cx, |_, _| {
        VecDeque::<String>::new()
    });
    let message = alerts.read(cx).front().cloned();
    let accepted = alerts.clone();
    let rejected = alerts.clone();
    let zone = |id: &'static str| {
        let accepted = accepted.clone();
        let rejected = rejected.clone();
        FileDropZone::new(id)
            .accept(["image/*"])
            .on_files(move |files, cx| {
                if !files.accepted.is_empty() {
                    let names = files
                        .accepted
                        .iter()
                        .map(|path| story_name(path))
                        .collect::<Vec<_>>()
                        .join(", ");
                    accepted.update(cx, |messages, cx| {
                        messages.push_back(format!("Files: {names}"));
                        cx.notify();
                    });
                }
            })
            .on_rejected(move |files, cx| {
                let reports = files
                    .iter()
                    .map(|file| {
                        let name = story_name(&file.path);
                        let reasons = file
                            .reasons
                            .iter()
                            .map(error_reason)
                            .collect::<Vec<_>>()
                            .join(", ");
                        format!("{name} rejected, reasons: {reasons}")
                    })
                    .collect::<Vec<_>>()
                    .join(". ");
                rejected.update(cx, |messages, cx| {
                    messages.push_back(format!("Files: {reports}"));
                    cx.notify();
                });
            })
    };
    let custom_texts = |zone: FileDropZone| {
        zone.title("Lorem ipsum dolor sit amet")
            .description("Duis consequat commodo eros sit")
            .button_text("Upload")
    };
    let rtl = direction(cx).is_rtl();
    let content = v_flex()
        .w_full()
        .gap(spacing::X8)
        .when(rtl, |frame| frame.text_right());
    let content = match id {
        "default" => content.child(zone("file-drop-zone-story-default")),
        "custom-texts" => content.child(custom_texts(zone("file-drop-zone-story-custom-texts"))),
        "disabled" => content.child(zone("file-drop-zone-story-disabled").disabled(true)),
        "errors" => content
            .child(state_example(
                "With Error Message",
                zone("file-drop-zone-story-error").error_message(ERROR),
            ))
            .child(state_example(
                "With Validation State Error",
                zone("file-drop-zone-story-invalid").invalid(true),
            )),
        "icons" => content
            .child(state_example(
                "No Icon",
                zone("file-drop-zone-story-no-icon").icon(None),
            ))
            .child(state_example(
                "Custom Icon",
                zone("file-drop-zone-story-icon").icon(IconName::DatabaseFill),
            ))
            .child(state_example(
                "No Error Icon",
                zone("file-drop-zone-story-no-error-icon")
                    .error_message(ERROR)
                    .error_icon(None),
            ))
            .child(state_example(
                "Custom Error Icon",
                zone("file-drop-zone-story-error-icon")
                    .error_message(ERROR)
                    .error_icon(IconName::HeartCrack),
            )),
        "custom-layout" => content.child(
            custom_texts(zone("file-drop-zone-story-layout"))
                .icon(IconName::FolderOpenFill)
                .layout(move |parts| {
                    h_flex()
                        .when(rtl, |row| row.flex_row_reverse())
                        .justify_between()
                        .items_center()
                        .gap(spacing::X4)
                        .child(
                            h_flex()
                                .when(rtl, |row| row.flex_row_reverse())
                                .items_center()
                                .min_w_0()
                                .gap(spacing::X8)
                                .children(parts.icon)
                                .child(
                                    v_flex()
                                        .min_w_0()
                                        .child(parts.title)
                                        .children(parts.description),
                                ),
                        )
                        .child(parts.button)
                }),
        ),
        _ => unreachable!(),
    };

    let dismiss = move |_: &mut Window, cx: &mut App| {
        alerts.update(cx, |messages, cx| {
            messages.pop_front();
            cx.notify();
        });
    };
    content.child(
        Dialog::new("file-drop-zone-story-result")
            .open(message.is_some())
            .initial_focus(DialogInitialFocus::Apply)
            .close_button(false)
            .width(px(384.0))
            .body(Text::new(message.unwrap_or_default()))
            .on_close(dismiss.clone())
            .apply_button("OK", dismiss),
    )
}

struct FileDropZoneDemo {
    events: Vec<SharedString>,
}

impl FileDropZoneDemo {
    fn caption(text: &'static str, theme: &Theme) -> impl IntoElement {
        div()
            .text_variant(TextVariant::Caption2, theme)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme.color.text_hint)
            .child(text)
    }

    fn record(&mut self, message: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.events.push(message.into());
        if self.events.len() > 8 {
            self.events.remove(0);
        }
        cx.notify();
    }

    fn on_files(cx: &mut Context<Self>) -> impl Fn(DroppedFiles, &mut App) + 'static {
        let entity = cx.entity().downgrade();
        move |files, app| {
            let _ = entity.update(app, |this: &mut FileDropZoneDemo, cx| {
                this.record(
                    format!(
                        "{} accepted, {} rejected",
                        files.accepted.len(),
                        files.rejected.len()
                    ),
                    cx,
                );
            });
        }
    }

    fn on_rejected(cx: &mut Context<Self>) -> impl Fn(&[RejectedFile], &mut App) + 'static {
        let entity = cx.entity().downgrade();
        move |files, app| {
            let _ = entity.update(app, |this: &mut FileDropZoneDemo, cx| {
                let file = &files[0];
                let reasons = file
                    .reasons
                    .iter()
                    .map(|reason| match reason {
                        FileRejectionReason::InvalidType => "Invalid file type",
                        FileRejectionReason::TooManyFiles => "Too many files",
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                let name = file.path.file_name().unwrap_or_default().to_string_lossy();
                this.record(format!("{name} · {reasons}"), cx);
            });
        }
    }
}

impl Render for FileDropZoneDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let log = self
            .events
            .last()
            .cloned()
            .unwrap_or_else(|| "Drop files here or use the native picker".into());

        let mut events = h_flex().items_center().gap(px(12.0));
        for (index, event) in self.events.iter().rev().take(3).enumerate() {
            events = events.child(
                div()
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(theme.radius.s)
                    .bg(theme.color.base_generic)
                    .text_variant(TextVariant::Caption2, &theme)
                    .text_color(theme.color.text_secondary)
                    .child(format!("{}. {}", index + 1, event)),
            );
        }

        v_flex()
            .gap(px(24.0))
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Default (single)", &theme))
                    .child(
                        FileDropZone::new("dropzone-default")
                            .accept(["image/*"])
                            .on_files(Self::on_files(cx))
                            .on_rejected(Self::on_rejected(cx)),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Multiple files", &theme))
                    .child(
                        FileDropZone::new("dropzone-multiple")
                            .multiple(true)
                            .accept(["image/*"])
                            .on_files(Self::on_files(cx)),
                    ),
            )
            .child(
                v_flex()
                    .gap(spacing::X2)
                    .child(Self::caption("Custom layout", &theme))
                    .child(
                        FileDropZone::new("dropzone-inline")
                            .title("Upload project images")
                            .description("PNG or JPG")
                            .icon(IconName::FolderOpenFill)
                            .button_text("Upload")
                            .accept([".png", ".jpg", ".jpeg"])
                            .on_files(Self::on_files(cx))
                            .layout(|parts| {
                                h_flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(spacing::X4)
                                    .child(
                                        h_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .items_center()
                                            .gap(spacing::X8)
                                            .children(parts.icon)
                                            .child(
                                                v_flex()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .child(parts.title)
                                                    .children(parts.description),
                                            ),
                                    )
                                    .child(parts.button)
                            }),
                    ),
            )
            .child(
                h_flex()
                    .items_start()
                    .gap(px(16.0))
                    .child(
                        v_flex()
                            .flex_1()
                            .gap(px(8.0))
                            .child(Self::caption("Single file with description", &theme))
                            .child(
                                FileDropZone::new("dropzone-single")
                                    .multiple(false)
                                    .description("PNG or JPEG")
                                    .accept(["image/png", "image/jpeg"])
                                    .on_files(Self::on_files(cx)),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .gap(px(8.0))
                            .child(Self::caption("Custom texts and icon", &theme))
                            .child(
                                FileDropZone::new("dropzone-custom")
                                    .title("Upload your data")
                                    .description("CSV or JSON")
                                    .button_text("Browse…")
                                    .icon(IconName::FileArrowUp)
                                    .accept(["csv", "json"])
                                    .on_files(Self::on_files(cx)),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .items_start()
                    .gap(px(16.0))
                    .child(
                        v_flex()
                            .flex_1()
                            .gap(px(8.0))
                            .child(Self::caption("Error state", &theme))
                            .child(
                                FileDropZone::new("dropzone-error")
                                    .error_message("File is too large")
                                    .invalid(true),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .gap(px(8.0))
                            .child(Self::caption("Disabled", &theme))
                            .child(FileDropZone::new("dropzone-disabled").disabled(true)),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Native file drop / picker results", &theme))
                    .child(
                        div()
                            .text_variant(TextVariant::Body1, &theme)
                            .text_color(theme.color.text_secondary)
                            .child(log),
                    )
                    .child(events),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-file-drop-zone", cx, |_, _cx| FileDropZoneDemo {
        events: Vec::new(),
    })
}
