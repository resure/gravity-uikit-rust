//! Gallery section: FilePreview.
//!
//! Mirrors the Gravity UI Storybook "FilePreview" stories: the default card with its action
//! panel, the collage of every file type plus an image preview, the selected cards, the
//! `default`/`compact` views, and the variants without a click handler or without action
//! tooltips. The port's extension states (image loading/error, a remote image URL placeholder
//! and forced-visible actions) are shown in their own block at the end.
//!
//! Every card click toggles its selection and every action reports into the state entity, so the
//! controlled `selected` / `on_click` loop is visible in the gallery. Hover a card (or focus it
//! with Tab) to reveal the actions panel, exactly like the desktop web component.

use std::path::PathBuf;

use gpui::{
    App, ClickEvent, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    FilePreview, FilePreviewAction, FilePreviewImage, FilePreviewImageState, FilePreviewView,
    FileType, h_flex, v_flex,
};

/// The Storybook image used by the Collage/View/Selected stories, downloaded next to the
/// reference screenshots so the gallery does not depend on the network.
///
/// It is pre-cropped to the 3:2 ratio of the 96×64 thumbnail: GPUI paints `object_fit: cover`
/// images on a quad that can exceed the element bounds (where the rounded corners are lost), so
/// an exactly matching ratio is what makes the demo show the intended 4px corner radius.
const IMAGE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../reference/file_preview/changelog-dialog-picture-2--3x2.png"
);

fn image_path() -> PathBuf {
    PathBuf::from(IMAGE)
}

/// A file name Gravity's MIME map resolves to `text`, used by the Default story.
const TEXT_FILE: &str = "my-file.docs";

struct FilePreviewDemo {
    /// The card selected by the last click.
    selected: Option<&'static str>,
    /// The title of the last action that fired.
    last_action: SharedString,
}

impl FilePreviewDemo {
    fn new() -> Self {
        Self {
            selected: Some("selected-file"),
            last_action: "none".into(),
        }
    }

    fn caption(text: impl Into<SharedString>) -> Text {
        Text::new(text.into())
            .variant(TextVariant::Subheader3)
            .color(TextColor::Secondary)
    }

    /// Toggles the demo selection for `id`.
    fn toggle(
        cx: &mut Context<Self>,
        id: &'static str,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        cx.listener(
            move |this: &mut FilePreviewDemo, _: &ClickEvent, _window, cx| {
                this.selected = if this.selected == Some(id) {
                    None
                } else {
                    Some(id)
                };
                cx.notify();
            },
        )
    }

    /// The two actions of the Storybook Default/Collage stories.
    fn actions(cx: &mut Context<Self>) -> Vec<FilePreviewAction> {
        vec![
            FilePreviewAction::new("open", "Open on drive", IconName::Link).on_click(cx.listener(
                |this: &mut FilePreviewDemo, _: &ClickEvent, _window, cx| {
                    this.last_action = "open on drive".into();
                    cx.notify();
                },
            )),
            FilePreviewAction::new("delete", "Delete a file", IconName::Xmark).on_click(
                cx.listener(|this: &mut FilePreviewDemo, _: &ClickEvent, _window, cx| {
                    this.last_action = "delete a file".into();
                    cx.notify();
                }),
            ),
        ]
    }

    /// The actions of the "WithoutActionTooltip" story: the same buttons without tooltips.
    fn actions_without_tooltips(cx: &mut Context<Self>) -> Vec<FilePreviewAction> {
        vec![
            FilePreviewAction::new("open", "Open on drive", IconName::Link)
                .tooltip(false)
                .on_click(cx.listener(
                    |this: &mut FilePreviewDemo, _: &ClickEvent, _window, cx| {
                        this.last_action = "open on drive (no tooltip)".into();
                        cx.notify();
                    },
                )),
            FilePreviewAction::new("delete", "Delete a file", IconName::Xmark)
                .tooltip(false)
                .on_click(cx.listener(
                    |this: &mut FilePreviewDemo, _: &ClickEvent, _window, cx| {
                        this.last_action = "delete a file (no tooltip)".into();
                        cx.notify();
                    },
                )),
        ]
    }

    /// The Collage card of one file type (`file.name = file.type` in the story).
    fn collage_card(&self, file_type: FileType, cx: &mut Context<Self>) -> FilePreview {
        let name = file_type.name().to_string();
        FilePreview::new(format!("collage-{name}"), name)
            .file_type(file_type)
            .actions(Self::actions(cx))
    }
}

impl Render for FilePreviewDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The sections are laid out in three columns so the whole Storybook coverage fits a
        // single gallery window (the screenshots are taken without scrolling).
        fn block(caption: Text, content: impl IntoElement) -> impl IntoElement {
            v_flex().gap(px(8.0)).child(caption).child(content)
        }

        // The story's collage order: every file type with the image preview spliced in after
        // "code" (`items.splice(4, 0, …)` in FilePreview.stories.tsx).
        let cell = |content: FilePreview| h_flex().w(px(128.0)).justify_center().child(content);
        let mut collage = h_flex().flex_wrap().items_start().gap(px(8.0)).w(px(400.0));
        for file_type in FileType::ALL {
            if file_type == FileType::Archive {
                collage = collage.child(cell(
                    FilePreview::new("collage-image", "my-image-from-thailand.jpg")
                        .file_type(FileType::Image)
                        .image_path(image_path())
                        .actions(Self::actions(cx)),
                ));
            }
            collage = collage.child(cell(self.collage_card(file_type, cx)));
        }

        let interactive = FilePreview::new("interactive", TEXT_FILE)
            .file_type(FileType::Text)
            .description("Click the card to select it, hover for actions")
            .selected(self.selected == Some("interactive"))
            .actions(Self::actions(cx))
            .on_click(Self::toggle(cx, "interactive"));

        let status = h_flex()
            .items_center()
            .gap(px(16.0))
            .child(
                Text::new(format!("Selected: {}", self.selected.unwrap_or("none")))
                    .color(TextColor::Secondary)
                    .variant(TextVariant::Body2),
            )
            .child(
                Text::new(format!("Last action: {}", self.last_action))
                    .color(TextColor::Secondary)
                    .variant(TextVariant::Body2),
            );

        // "NoClickable" story: no click handler without actions, actions only, and both.
        let no_clickable = h_flex()
            .items_start()
            .gap(px(16.0))
            .child(FilePreview::new("no-clickable", "No clickable").file_type(FileType::Text))
            .child(
                FilePreview::new("actions-only", "No clickable with actions")
                    .file_type(FileType::Text)
                    .actions(Self::actions(cx)),
            )
            .child(
                FilePreview::new("clickable", "Clickable with actions")
                    .file_type(FileType::Text)
                    .actions(Self::actions(cx))
                    .on_click(Self::toggle(cx, "clickable")),
            );

        // "Selected" story: the default and compact views with the brand outline.
        let selected_file_row = h_flex()
            .items_start()
            .gap(px(8.0))
            .w(px(400.0))
            .child(div().w(px(110.0)).child(Self::caption("File")))
            .child(
                FilePreview::new("selected-file", "file")
                    .file_type(FileType::Text)
                    .selected(true),
            )
            .child(
                FilePreview::new("selected-file-compact", "file")
                    .file_type(FileType::Text)
                    .view(FilePreviewView::Compact)
                    .selected(true),
            );

        let selected_image_row = h_flex()
            .items_start()
            .gap(px(8.0))
            .w(px(400.0))
            .child(div().w(px(110.0)).child(Self::caption("Image")))
            .child(
                FilePreview::new("selected-image", "image")
                    .file_type(FileType::Image)
                    .image_path(image_path())
                    .selected(true),
            )
            .child(
                FilePreview::new("selected-image-compact", "image")
                    .file_type(FileType::Image)
                    .image_path(image_path())
                    .view(FilePreviewView::Compact)
                    .selected(true),
            );

        // "View" story: default and compact, file and image.
        let view_row = h_flex()
            .items_start()
            .gap(px(8.0))
            .w(px(400.0))
            .child(div().w(px(110.0)).child(Self::caption("Default")))
            .child(FilePreview::new("view-file", "file").file_type(FileType::Text))
            .child(
                FilePreview::new("view-image", "image")
                    .file_type(FileType::Image)
                    .image_path(image_path()),
            );
        let compact_row = h_flex()
            .items_start()
            .gap(px(8.0))
            .w(px(400.0))
            .child(div().w(px(110.0)).child(Self::caption("Compact")))
            .child(
                FilePreview::new("compact-file", "file")
                    .file_type(FileType::Text)
                    .view(FilePreviewView::Compact),
            )
            .child(
                FilePreview::new("compact-image", "image")
                    .file_type(FileType::Image)
                    .image_path(image_path())
                    .view(FilePreviewView::Compact),
            );

        let without_tooltips = FilePreview::new("without-tooltips", "Clicable without tooltip")
            .file_type(FileType::Text)
            .actions(Self::actions_without_tooltips(cx))
            .on_click(Self::toggle(cx, "without-tooltips"));

        // Extension states: loading/error thumbnails, a remote URL placeholder and an actions
        // panel that is always visible.
        let image_states = h_flex()
            .items_start()
            .gap(px(24.0))
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Loading (extension)"))
                    .child(
                        FilePreviewImage::new("extension-loading", FileType::Image)
                            .state(FilePreviewImageState::Loading),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Error (extension)"))
                    .child(
                        FilePreviewImage::new("extension-error", FileType::Image)
                            .state(FilePreviewImageState::Error),
                    ),
            );
        let extra_cards = h_flex()
            .items_start()
            .gap(px(24.0))
            .child(
                FilePreview::new("extension-remote", "remote-photo.png")
                    .file_type(FileType::Image)
                    .image_url("https://example.com/photo.png")
                    .description("Remote URL → placeholder"),
            )
            .child(
                FilePreview::new("extension-actions", "actions-always-visible")
                    .file_type(FileType::Pdf)
                    .description("Actions forced visible")
                    .actions_visible(true)
                    .actions(Self::actions(cx)),
            );

        let left_column = v_flex()
            .gap(px(24.0))
            .w(px(400.0))
            .child(block(
                Self::caption("Default (hover to reveal actions)"),
                v_flex().gap(px(8.0)).child(interactive).child(status),
            ))
            .child(block(
                Self::caption("Collage (every file type + image preview)"),
                collage,
            ));

        let middle_column = v_flex()
            .gap(px(24.0))
            .w(px(420.0))
            .child(block(Self::caption("No clickable"), no_clickable))
            .child(block(
                Self::caption("Selected"),
                v_flex()
                    .gap(px(8.0))
                    .child(selected_file_row)
                    .child(selected_image_row),
            ))
            .child(block(
                Self::caption("View"),
                v_flex().gap(px(8.0)).child(view_row).child(compact_row),
            ));

        let right_column = v_flex()
            .gap(px(24.0))
            .w(px(300.0))
            .child(block(
                Self::caption("Without action tooltip"),
                without_tooltips,
            ))
            .child(block(
                Self::caption("Extension states"),
                v_flex()
                    .gap(px(12.0))
                    .child(image_states)
                    .child(extra_cards),
            ));

        h_flex()
            .items_start()
            .gap(px(32.0))
            .child(left_column)
            .child(middle_column)
            .child(right_column)
    }
}

/// Renders the section content (the gallery wraps it with the section header).
pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-file-preview", cx, |_window, _cx| {
        FilePreviewDemo::new()
    })
}
