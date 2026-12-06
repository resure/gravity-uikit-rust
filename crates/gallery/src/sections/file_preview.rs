//! Gallery section: FilePreview.
//!
//! Mirrors the Gravity UI Storybook "FilePreview" stories: the default card with its action
//! panel, the collage of every file type plus an image preview, the selected cards, the
//! `default`/`compact` views, and the variants without a click handler or without action
//! tooltips, plus the mobile action sheet and inline image loading.
//!
//! Every card click toggles its selection and every action reports into the state entity, so the
//! controlled `selected` / `on_click` loop is visible in the gallery. Hover a card (or focus it
//! with Tab) to reveal the actions panel, exactly like the desktop web component.

use std::path::PathBuf;

use gpui::{
    App, ClickEvent, Context, Div, ElementId, IntoElement, Render, SharedString, Window, div,
    prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    ActionTooltip, ButtonPin, ButtonSize, DropdownMenu, FilePreview, FilePreviewAction,
    FilePreviewImage, FilePreviewImageState, FilePreviewView, FileType, MenuItem, MenuSize,
    ThemeProvider, h_flex, v_flex,
};

use gravity_uikit::styling::keyed_focus_handle;
use gravity_uikit::theme::{direction, is_mobile};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "collage",
        title: "Collage",
    },
    ExampleInfo {
        id: "no-clickable",
        title: "No Clickable",
    },
    ExampleInfo {
        id: "selected",
        title: "Selected",
    },
    ExampleInfo {
        id: "without-action-tooltip",
        title: "Without Action Tooltip",
    },
    ExampleInfo {
        id: "view",
        title: "View",
    },
    ExampleInfo {
        id: "custom-menu-in-desktop-compact-mode",
        title: "Custom Menu In Desktop Compact Mode",
    },
];

fn story_file(id: &'static str, name: &'static str) -> FilePreview {
    FilePreview::new(id, name).file_type(FileType::Text)
}

fn story_image(id: &'static str, name: &'static str) -> FilePreview {
    FilePreview::new(id, name)
        .file_type(FileType::Image)
        .image_path(image_path())
}

fn story_action(id: &'static str, title: &'static str, icon: IconName) -> FilePreviewAction {
    FilePreviewAction::new(id, title, icon).on_click(|_, _, _| {})
}

fn close_action() -> FilePreviewAction {
    story_action("close", "Close", IconName::Xmark)
}

fn story_row(rtl: bool) -> Div {
    h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .items_center()
}

fn cell(child: impl IntoElement) -> Div {
    h_flex()
        .w(px(128.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(child)
}

fn story_grid(cells: impl IntoIterator<Item = Div>, rtl: bool) -> Div {
    story_row(rtl)
        .w(px(400.0))
        .flex_shrink_0()
        .flex_wrap()
        .gap(px(8.0))
        .children(cells)
}

fn compact_menu(window: &mut Window, cx: &mut App) -> Div {
    const ID: &str = "file-preview-story-compact-menu";
    const GROUP: &str = "file-preview-story-compact";
    let scope_focus = keyed_focus_handle(ElementId::Name(GROUP.into()), window, cx)
        .0
        .tab_stop(false);
    let open = window.use_keyed_state("file-preview-story-compact-open", cx, |_, _| false);
    let menu_open = *open.read(cx);
    let visible = scope_focus.contains_focused(window, cx) || menu_open || is_mobile(cx);
    let rtl = direction(cx).is_rtl();
    let menu = DropdownMenu::new(ID)
        .trigger_outline(px(12.0))
        .size(MenuSize::S)
        .trigger(
            ActionTooltip::new("Actions")
                .trigger(
                    "file-preview-story-compact-tip",
                    Button::icon(
                        "file-preview-story-compact-trigger",
                        IconName::EllipsisVertical,
                    )
                    .raised()
                    .pin(ButtonPin::CircleCircle)
                    .size(ButtonSize::S)
                    .focusable(false),
                )
                .disabled(menu_open),
        )
        .items([
            MenuItem::new("drive", "open on drive").icon(IconName::Link),
            MenuItem::new("delete", "delete a file").icon(IconName::Xmark),
        ])
        .on_open_change(move |value, _, cx| {
            open.update(cx, |open, cx| {
                *open = value;
                cx.notify();
            });
        });
    div()
        .group(GROUP)
        .track_focus(&scope_focus)
        .relative()
        .flex_shrink_0()
        .child(
            story_image("file-preview-story-compact-image", "image with actions")
                .view(FilePreviewView::Compact),
        )
        .child(
            div()
                .absolute()
                .top(px(-4.0))
                .when_else(
                    rtl,
                    |trigger| trigger.left(px(-4.0)),
                    |trigger| trigger.right(px(-4.0)),
                )
                .when(!visible, |trigger| {
                    trigger
                        .opacity(0.0)
                        .group_hover(GROUP, |style| style.opacity(1.0))
                })
                .child(menu),
        )
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let rtl = direction(cx).is_rtl();
    let frame = story_row(rtl).w_full().items_start();
    let compact = |preview: FilePreview| preview.view(FilePreviewView::Compact);

    match id {
        "default" => frame.child(
            story_file("file-preview-story-default", TEXT_FILE)
                .on_click(|_, _, _| {})
                .actions([story_action("link", "Link", IconName::Link), close_action()]),
        ),
        "collage" => {
            let entries = FileType::ALL.into_iter().map(|file_type| {
                cell(
                    FilePreview::new(
                        format!("file-preview-story-{}", file_type.name()),
                        file_type.name(),
                    )
                    .file_type(file_type)
                    .on_click(|_, _, _| {})
                    .actions([
                        story_action("open", "open on drive", IconName::Link),
                        story_action("delete", "delete a file", IconName::Xmark),
                    ]),
                )
            });
            let mut cells = entries.collect::<Vec<_>>();
            cells.insert(
                4,
                cell(
                    story_image(
                        "file-preview-story-collage-image",
                        "my-image-from-thailand.jpg",
                    )
                    .actions([
                        story_action("hint", "some hint", IconName::CircleExclamation),
                        close_action(),
                    ]),
                ),
            );
            frame.child(story_grid(cells, rtl))
        }
        "no-clickable" => frame
            .gap(px(16.0))
            .child(story_file("file-preview-story-no-click", "No clickable"))
            .child(
                story_file(
                    "file-preview-story-actions-only",
                    "No clickable with actions",
                )
                .action(close_action()),
            )
            .child(
                story_file("file-preview-story-clickable", "Clickable with actions")
                    .action(close_action())
                    .on_click(|_, _, _| {}),
            ),
        "selected" => frame.child(story_grid(
            [
                cell(Text::new("File")),
                cell(story_file("file-preview-story-selected-file", "file").selected(true)),
                cell(
                    compact(story_file(
                        "file-preview-story-selected-file-compact",
                        "Size s file",
                    ))
                    .selected(true),
                ),
                cell(Text::new("Image")),
                cell(story_image("file-preview-story-selected-image", "image").selected(true)),
                cell(
                    compact(story_image(
                        "file-preview-story-selected-image-compact",
                        "image",
                    ))
                    .selected(true),
                ),
            ],
            rtl,
        )),
        "without-action-tooltip" => frame.child(
            story_file("file-preview-story-without-tip", "Clicable without tooltip")
                .action(close_action().tooltip(false))
                .on_click(|_, _, _| {}),
        ),
        "view" => frame.child(story_grid(
            [
                cell(Text::new("Default")),
                cell(story_file("file-preview-story-view-file", "file")),
                cell(story_image("file-preview-story-view-image", "image")),
                cell(Text::new("Compact")),
                cell(compact(story_file(
                    "file-preview-story-view-file-compact",
                    "Size s file",
                ))),
                cell(compact(story_image(
                    "file-preview-story-view-image-compact",
                    "image",
                ))),
            ],
            rtl,
        )),
        "custom-menu-in-desktop-compact-mode" => frame.child(compact_menu(window, cx)),
        _ => unreachable!(),
    }
}

// The pinned Storybook stories use this source image at both thumbnail aspect ratios.
const IMAGE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../reference/file_preview/changelog-dialog-picture-2.jpg"
);

const INLINE_IMAGE: &str = concat!(
    "data:image/jpeg;base64,/9j/4AAQSkZJRgABAQAASABIAAD/2wBDABsSFBcUERsXFhceHBsgKEIrKCUlKFE6PTBCYFVlZ",
    "F9VXVtqeJmBanGQc1tdhbWGkJ6jq62rZ4C8ybqmx5moq6T/2wBDARweHigjKE4rK06kbl1upKSkpKSkpKSkpKSkpKSkpKSkp",
    "KSkpKSkpKSkpKSkpKSkpKSkpKSkpKSkpKSkpKSkpKT/wAARCAAYACQDASIAAhEBAxEB/8QAGAABAQEBAQAAAAAAAAAAAAAAA",
    "AMEAQL/xAAmEAACAgEEAQIHAAAAAAAAAAABAgADEQQhMUESMlETIiMzYYHB/8QAFwEBAQEBAAAAAAAAAAAAAAAAAgABA//EA",
    "BsRAAMBAAMBAAAAAAAAAAAAAAABEQISITFR/9oADAMBAAIRAxEAPwDbqHB8CEDjllPtLo+aSWr55UTgItXbGx9txAHWZ3ek+",
    "oGTstp0qKYqJxnOPaZr1cPkkrj0sO52kEZWshQ3OZJ2RwyefzIfTnaLNoX4VXUakD7a2DpgYkFbbgGI+C+B5M91WKE+g/kpB",
    "wT1+INtqqVwSwGCSO4iWklqG5dR50q2BSbg3mG2yev7J2IPi2ZC5JBUHYn9xEsarpuvDVVWoQc777xEQNsj/9k=",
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

    fn action(
        cx: &mut Context<Self>,
        id: &'static str,
        title: &'static str,
        icon: IconName,
    ) -> FilePreviewAction {
        FilePreviewAction::new(id, title, icon).on_click(cx.listener(
            move |this: &mut FilePreviewDemo, _: &ClickEvent, _window, cx| {
                this.last_action = title.into();
                cx.notify();
            },
        ))
    }

    fn actions(cx: &mut Context<Self>) -> [FilePreviewAction; 2] {
        [
            Self::action(cx, "open", "open on drive", IconName::Link),
            Self::action(cx, "delete", "delete a file", IconName::Xmark),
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
        fn block(caption: Text, content: impl IntoElement) -> impl IntoElement {
            v_flex().gap(px(8.0)).child(caption).child(content)
        }

        let rtl = gravity_uikit::theme::direction(cx).is_rtl();
        let row = || h_flex().when(rtl, gpui::Styled::flex_row_reverse);

        // The story's collage order: every file type with the image preview spliced in after
        // "code" (`items.splice(4, 0, …)` in FilePreview.stories.tsx).
        let cell = |content: FilePreview| h_flex().w(px(128.0)).justify_center().child(content);
        let mut collage = row()
            .flex_wrap()
            .items_start()
            .gap(px(8.0))
            .w(px(400.0))
            .max_w_full();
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
            .selected(self.selected == Some("interactive"))
            .actions([
                Self::action(cx, "link", "Link", IconName::Link),
                Self::action(cx, "close", "Close", IconName::Xmark),
            ])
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
        let no_clickable = row()
            .items_start()
            .gap(px(16.0))
            .child(FilePreview::new("no-clickable", "No clickable").file_type(FileType::Text))
            .child(
                FilePreview::new("actions-only", "No clickable with actions")
                    .file_type(FileType::Text)
                    .action(Self::action(cx, "close", "Close", IconName::Xmark)),
            )
            .child(
                FilePreview::new("clickable", "Clickable with actions")
                    .file_type(FileType::Text)
                    .action(Self::action(cx, "close", "Close", IconName::Xmark))
                    .on_click(Self::toggle(cx, "clickable")),
            );

        // "Selected" story: the default and compact views with the brand outline.
        let selected_file_row = row()
            .items_start()
            .flex_wrap()
            .gap(px(8.0))
            .w(px(400.0))
            .max_w_full()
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

        let selected_image_row = row()
            .items_start()
            .flex_wrap()
            .gap(px(8.0))
            .w(px(400.0))
            .max_w_full()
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
        let view_row = row()
            .items_start()
            .flex_wrap()
            .gap(px(8.0))
            .w(px(400.0))
            .max_w_full()
            .child(div().w(px(110.0)).child(Self::caption("Default")))
            .child(FilePreview::new("view-file", "file").file_type(FileType::Text))
            .child(
                FilePreview::new("view-image", "image")
                    .file_type(FileType::Image)
                    .image_path(image_path()),
            );
        let compact_row = row()
            .items_start()
            .flex_wrap()
            .gap(px(8.0))
            .w(px(400.0))
            .max_w_full()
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
            .action(Self::action(cx, "close", "Close", IconName::Xmark).tooltip(false))
            .on_click(Self::toggle(cx, "without-tooltips"));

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
                FilePreview::new("extension-fallback", "broken-image.png")
                    .image_url("data:image/png;base64,broken")
                    .description("Image fallback"),
            )
            .child(
                FilePreview::new("extension-actions", "actions-always-visible")
                    .file_type(FileType::Pdf)
                    .description("Actions forced visible")
                    .actions_visible(true)
                    .actions(Self::actions(cx)),
            );

        let mobile_cards = ThemeProvider::new(cx.theme().clone())
            .id("gallery-file-preview-mobile")
            .mobile(true)
            .child(
                row()
                    .items_start()
                    .flex_wrap()
                    .gap(px(16.0))
                    .child(
                        FilePreview::new("mobile-file", TEXT_FILE)
                            .file_type(FileType::Text)
                            .actions(Self::actions(cx)),
                    )
                    .child(
                        FilePreview::new("mobile-image", "inline-image.jpg")
                            .image_url(INLINE_IMAGE)
                            .actions(Self::actions(cx)),
                    )
                    .child(
                        FilePreview::new("mobile-file-desktop", TEXT_FILE)
                            .file_type(FileType::Text)
                            .description("Desktop override")
                            .mobile(false)
                            .actions(Self::actions(cx)),
                    ),
            );

        let left_column = v_flex()
            .gap(px(24.0))
            .w(px(400.0))
            .max_w_full()
            .child(block(
                Self::caption(if gravity_uikit::theme::is_mobile(cx) {
                    "Default"
                } else {
                    "Default (hover to reveal actions)"
                }),
                v_flex().gap(px(8.0)).child(interactive).child(status),
            ))
            .child(block(
                Self::caption("Collage (every file type + image preview)"),
                collage,
            ));

        let middle_column = v_flex()
            .gap(px(24.0))
            .w(px(420.0))
            .max_w_full()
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
            .max_w_full()
            .child(block(Self::caption("Mobile context"), mobile_cards))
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
            .flex_wrap()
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
