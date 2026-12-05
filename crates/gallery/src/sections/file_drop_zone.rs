//! Gallery section: FileDropZone.
//!
//! Mirrors the Gravity UI Storybook "FileDropZone" stories: default, single file, custom texts,
//! error state, disabled and accepted file types. The interactive zones are wired to GPUI's native
//! file drop (`ExternalPaths`) and native file picker; the demo prints the accepted/rejected file
//! counts under the zones.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{DroppedFiles, FileDropZone, h_flex, v_flex};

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

    fn on_files(cx: &mut Context<Self>) -> impl Fn(DroppedFiles, &mut App) + 'static {
        let entity = cx.entity().downgrade();
        move |files, app| {
            let _ = entity.update(app, |this: &mut FileDropZoneDemo, cx| {
                this.events.push(SharedString::from(format!(
                    "{} accepted, {} rejected",
                    files.accepted.len(),
                    files.rejected.len()
                )));
                if this.events.len() > 8 {
                    this.events.remove(0);
                }
                cx.notify();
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
                    .child(FileDropZone::new("dropzone-default").on_files(Self::on_files(cx))),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Multiple files", &theme))
                    .child(
                        FileDropZone::new("dropzone-multiple")
                            .multiple(true)
                            .on_files(Self::on_files(cx)),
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
                                    .description("PNG, JPG up to 10 MB")
                                    .accept(["png", "jpg"])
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
