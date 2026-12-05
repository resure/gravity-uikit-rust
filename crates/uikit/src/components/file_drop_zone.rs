//! Gravity [`FileDropZone`] — a dashed drop area for files.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/FileDropZone/`: `FileDropZone.tsx`,
//! `FileDropZone.scss` (CSS block `.g-file-drop-zone`), the `parts/FileDropZone.{Icon,Title,
//! Description,Button}` sub-components and the `en.json` i18n strings. Visual metrics follow the
//! SCSS exactly: 1px *dashed* `line-generic-active` border, `border-radius-l`, 16px padding,
//! centred icon (16px, `text-info`) with a 4px bottom margin, `subheader-1` title, `body-1`
//! secondary description and a 12px gap above the default `normal` button.
//!
//! ## Desktop behaviour (deviations from the web component)
//!
//! * **OS drag & drop is wired**: GPUI 0.2.2 turns native file drags into an
//!   [`gpui::ExternalPaths`] drag value, so this component uses `on_drop` to receive dropped files
//!   and `drag_over` to paint the Gravity `_drag-hover` / `_invalid-drag` styles (info background
//!   for accepted files, danger background when `accept` rejects them).
//! * **"Select a file" uses the native picker**: GPUI has no hidden `<input type="file">`; the
//!   zone click calls `App::prompt_for_paths` (`PathPromptOptions`), and the returned paths go
//!   through the same accept/reject filter and `on_files` callback. The inner button is
//!   decorative, exactly like the `component="span"` button of the web component — the zone owns
//!   the click.
//! * `accept` filters by file extension because `PathPromptOptions` cannot restrict the native
//!   dialog; rejected files are reported separately (Gravity's `onUpdateAccepted` /
//!   `onUpdateRejected` pair becomes [`DroppedFiles`]).
//! * There is no `errorIcon` customisation in the SCSS other than an icon swap; both icons are
//!   configurable with [`FileDropZone::icon`] / [`FileDropZone::error_icon`].
//! * `aria-*`, `data-qa` and the CSS custom-property API are not part of GPUI.

use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, ExternalPaths, IntoElement, PathPromptOptions, RenderOnce,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::icons::{Icon, IconName as GravityIconName};
use crate::styling::{keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, spacing};
use crate::typography::{Text, TextColor, TextVariant};

/// The files produced by a drop or by the native file picker.
///
/// Mirrors the `onUpdate(acceptedItems, rejectedItems)` contract of the web component: paths whose
/// extension is not listed in [`FileDropZone::accept`] end up in `rejected`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DroppedFiles {
    /// Paths that passed the `accept` filter (all paths when `accept` is empty).
    pub accepted: Vec<PathBuf>,
    /// Paths rejected by the `accept` filter.
    pub rejected: Vec<PathBuf>,
}

impl DroppedFiles {
    /// Whether no paths were produced at all.
    pub fn is_empty(&self) -> bool {
        self.accepted.is_empty() && self.rejected.is_empty()
    }

    /// Partitions `paths` by the accepted file extensions (lower-cased, without dots).
    fn from_paths(paths: Vec<PathBuf>, accept: &[SharedString]) -> Self {
        if accept.is_empty() {
            return Self {
                accepted: paths,
                rejected: Vec::new(),
            };
        }
        let mut accepted = Vec::new();
        let mut rejected = Vec::new();
        for path in paths {
            let extension = path
                .extension()
                .and_then(|extension| extension.to_str())
                .map(|extension| extension.to_ascii_lowercase());
            match extension {
                Some(extension) if accept.iter().any(|item| item.as_ref() == extension) => {
                    accepted.push(path);
                }
                _ => rejected.push(path),
            }
        }
        Self { accepted, rejected }
    }
}

type FilesHandler = Rc<dyn Fn(DroppedFiles, &mut App) + 'static>;

/// A dashed drop zone for selecting or dropping files.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::FileDropZone;
/// # fn build() -> impl gpui::IntoElement {
/// FileDropZone::new("upload")
///     .title("Drag the file here or select it")
///     .accept(["png", "jpg"])
///     .on_files(|files, _cx| println!("accepted: {:?}", files.accepted))
/// # }
/// ```
#[derive(IntoElement)]
pub struct FileDropZone {
    id: SharedString,
    title: Option<SharedString>,
    description: Option<SharedString>,
    button_text: Option<SharedString>,
    icon: Option<GravityIconName>,
    error_icon: Option<GravityIconName>,
    error_message: Option<SharedString>,
    invalid: bool,
    accept: Vec<SharedString>,
    multiple: bool,
    disabled: bool,
    on_files: Option<FilesHandler>,
}

impl FileDropZone {
    /// The default single-file title (`label_title-single` i18n string).
    pub const TITLE_SINGLE: &'static str = "Drag the file here or select it";
    /// The default multiple-file title (`label_title-multiple` i18n string).
    pub const TITLE_MULTIPLE: &'static str = "Drag the files here or select them";
    /// The default single-file button label (`button_select-file-single` i18n string).
    pub const BUTTON_SINGLE: &'static str = "Select a file";
    /// The default multiple-file button label (`button_select-file-multiple` i18n string).
    pub const BUTTON_MULTIPLE: &'static str = "Select files";

    /// An empty single-file drop zone (Gravity `multiple` defaults to `false`).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: None,
            description: None,
            button_text: None,
            icon: Some(GravityIconName::CloudArrowUpIn),
            error_icon: Some(GravityIconName::CircleExclamation),
            error_message: None,
            invalid: false,
            accept: Vec::new(),
            multiple: false,
            disabled: false,
            on_files: None,
        }
    }

    /// The drop-zone title (Gravity `title`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The description under the title (Gravity `description`).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The label of the decorative "select file" button (Gravity `buttonText`).
    pub fn button_text(mut self, text: impl Into<SharedString>) -> Self {
        self.button_text = Some(text.into());
        self
    }

    /// The icon shown in the idle state; `None` hides it (Gravity `icon`).
    pub fn icon(mut self, icon: impl Into<Option<GravityIconName>>) -> Self {
        self.icon = icon.into();
        self
    }

    /// The icon shown in the error state (Gravity `errorIcon`); `None` hides it.
    pub fn error_icon(mut self, icon: impl Into<Option<GravityIconName>>) -> Self {
        self.error_icon = icon.into();
        self
    }

    /// An error message; replaces the title and switches the zone to the error state
    /// (Gravity `errorMessage`).
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error_message = Some(message.into());
        self
    }

    /// The invalid validation state (Gravity `validationState="invalid"`).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Accepted file extensions, e.g. `["png", "jpg"]` (Gravity `accept`, case-insensitive).
    pub fn accept(mut self, extensions: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.accept = extensions
            .into_iter()
            .map(|extension| {
                let extension = extension.into();
                SharedString::from(
                    extension
                        .as_ref()
                        .trim_start_matches('.')
                        .to_ascii_lowercase(),
                )
            })
            .collect();
        self
    }

    /// Whether several files can be selected/dropped (Gravity `multiple`, default `false`).
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the accepted and rejected paths after a drop or a native picker selection.
    pub fn on_files(mut self, handler: impl Fn(DroppedFiles, &mut App) + 'static) -> Self {
        self.on_files = Some(Rc::new(handler));
        self
    }

    /// The title text for the current `multiple` value.
    fn resolved_title(&self) -> SharedString {
        self.title.clone().unwrap_or_else(|| {
            if self.multiple {
                Self::TITLE_MULTIPLE.into()
            } else {
                Self::TITLE_SINGLE.into()
            }
        })
    }

    /// The button label for the current `multiple` value.
    fn resolved_button_text(&self) -> SharedString {
        self.button_text.clone().unwrap_or_else(|| {
            if self.multiple {
                Self::BUTTON_MULTIPLE.into()
            } else {
                Self::BUTTON_SINGLE.into()
            }
        })
    }

    /// Opens GPUI's native file picker and reports the result through `on_files`.
    fn open_native_picker(
        multiple: bool,
        accept: Vec<SharedString>,
        on_files: Option<FilesHandler>,
        cx: &mut App,
    ) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple,
            prompt: Some(if multiple {
                "Select files".into()
            } else {
                "Select a file".into()
            }),
        });
        cx.spawn(async move |cx| {
            let Ok(result) = receiver.await else {
                return;
            };
            let Ok(Some(paths)) = result else {
                return;
            };
            let files = DroppedFiles::from_paths(paths, &accept);
            if files.is_empty() {
                return;
            }
            let _ = cx.update(|cx| {
                if let Some(handler) = &on_files {
                    handler(files, cx);
                }
            });
        })
        .detach();
    }
}

impl fmt::Debug for FileDropZone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileDropZone")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("accept", &self.accept)
            .field("multiple", &self.multiple)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for FileDropZone {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme: Theme = cx.theme().clone();
        let element_id = ElementId::Name(self.id.clone());
        let (focus_handle, _) = keyed_focus_handle(element_id.clone(), window, cx);
        let focus_ring = theme.shadows.focus_ring.clone();

        let has_error = self.error_message.is_some() || self.invalid;
        let is_disabled = self.disabled;
        let multiple = self.multiple;
        let accept = self.accept.clone();
        let on_files = self.on_files.clone();
        // Resolve owned values up-front: the RenderOnce body moves some fields, and the strings
        // are needed in several branches.
        let id = self.id.clone();
        let title: SharedString = self
            .error_message
            .clone()
            .unwrap_or_else(|| self.resolved_title());
        let button_text = self.resolved_button_text();
        let description = self.description.clone();
        let icon = if has_error {
            self.error_icon
        } else {
            self.icon
        };

        let border_color = if has_error {
            theme.color.line_danger
        } else {
            theme.color.line_generic_active
        };
        let hover_border = if has_error {
            theme.color.line_danger
        } else {
            theme.color.line_info
        };
        let title_color = if is_disabled {
            theme.color.text_hint
        } else {
            theme.color.text_primary
        };

        let mut zone = v_flex()
            .id(element_id)
            .items_center()
            .justify_center()
            .text_center()
            .p(spacing::X4)
            .border_1()
            .border_dashed()
            .border_color(border_color)
            .rounded(theme.radius.l)
            .bg(theme.color.base_background)
            .text_color(title_color)
            .font_family(theme.font_sans)
            .text_size(theme.typography.body_1.font_size)
            .line_height(theme.typography.body_1.line_height)
            .track_focus(&focus_handle)
            .focus(move |zone| zone.border_color(hover_border).shadow(focus_ring.clone()));

        if is_disabled {
            zone = zone.cursor_default();
        } else {
            let accept_for_click = accept.clone();
            let on_files_for_click = on_files.clone();
            zone = zone
                .cursor_pointer()
                .hover(move |zone| zone.border_color(hover_border))
                .on_click(move |_event: &ClickEvent, _window, cx| {
                    Self::open_native_picker(
                        multiple,
                        accept_for_click.clone(),
                        on_files_for_click.clone(),
                        cx,
                    );
                });
        }

        // OS file drag & drop (GPUI turns native file drags into `ExternalPaths`), painting the
        // Gravity `_drag-hover` / `_invalid-drag` backgrounds while a suitable drag is over the
        // zone.
        if !is_disabled {
            let info_background = theme.color.base_info_light;
            let info_border = theme.color.line_info;
            let danger_background = theme.color.base_danger_light;
            let danger_border = theme.color.line_danger;
            let accept_for_style = accept.clone();
            zone = zone.drag_over::<ExternalPaths>(move |style, paths, _window, _cx| {
                let files = DroppedFiles::from_paths(paths.paths().to_vec(), &accept_for_style);
                if files.rejected.is_empty() {
                    style.bg(info_background).border_color(info_border)
                } else {
                    style.bg(danger_background).border_color(danger_border)
                }
            });
            let accept_for_drop = accept.clone();
            let on_files_for_drop = on_files.clone();
            zone = zone.on_drop::<ExternalPaths>(move |paths, _window, cx| {
                let files = DroppedFiles::from_paths(paths.paths().to_vec(), &accept_for_drop);
                if files.is_empty() {
                    return;
                }
                if let Some(handler) = &on_files_for_drop {
                    handler(files, cx);
                }
            });
        }

        // Icon: `CloudArrowUpIn` normally, `CircleExclamation` in the error state (Gravity's
        // `FileDropZoneIcon`); `text-info` colour, `text-danger` on error, `text-hint` disabled.
        if let Some(icon) = icon {
            let icon_color = if has_error {
                theme.color.text_danger
            } else if is_disabled {
                theme.color.text_hint
            } else {
                theme.color.text_info
            };
            zone = zone.child(
                div()
                    .text_color(icon_color)
                    .mb(spacing::X1)
                    .child(Icon::new(icon).size(px(16.0))),
            );
        }

        zone = zone.child(
            div()
                .font_family(theme.font_sans)
                .text_size(theme.typography.subheader_1.font_size)
                .line_height(theme.typography.subheader_1.line_height)
                .font_weight(theme.typography.subheader_1.font_weight)
                .text_color(title_color)
                .child(title),
        );

        if let Some(description) = description {
            zone = zone.child(
                Text::new(description)
                    .variant(TextVariant::Body1)
                    .color(TextColor::Secondary),
            );
        }

        // Decorative button, exactly like the web component's `component="span"` button: the drop
        // zone owns the click (and the focus).
        zone.child(
            div().mt(spacing::X3).child(
                Button::new(format!("{id}-button"))
                    .label(button_text)
                    .view(ButtonView::Normal)
                    .size(ButtonSize::M)
                    .focusable(false)
                    .tab_stop(false)
                    .disabled(is_disabled),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(value: &str) -> PathBuf {
        PathBuf::from(value)
    }

    #[test]
    fn accept_filter_partitions_paths() {
        let accept = vec![SharedString::from("png"), SharedString::from("jpg")];
        let files = DroppedFiles::from_paths(
            vec![
                path("/tmp/a.png"),
                path("/tmp/b.PNG"),
                path("/tmp/c.txt"),
                path("/tmp/d"),
                path("/tmp/e.jpg"),
            ],
            &accept,
        );
        assert_eq!(files.accepted.len(), 3);
        assert_eq!(files.rejected.len(), 2);
    }

    #[test]
    fn empty_accept_accepts_everything() {
        let files = DroppedFiles::from_paths(vec![path("/tmp/a"), path("/tmp/b.txt")], &[]);
        assert_eq!(files.accepted.len(), 2);
        assert!(files.rejected.is_empty());
        assert!(!files.is_empty());
    }

    #[test]
    fn defaults_match_gravity_i18n() {
        // Gravity's `multiple` prop defaults to `false` (README), so the default texts are the
        // singular i18n strings.
        let zone = FileDropZone::new("zone");
        assert!(!zone.multiple);
        assert_eq!(zone.resolved_title().as_ref(), FileDropZone::TITLE_SINGLE);
        assert_eq!(
            zone.resolved_button_text().as_ref(),
            FileDropZone::BUTTON_SINGLE
        );
        let multiple = FileDropZone::new("zone").multiple(true);
        assert_eq!(
            multiple.resolved_title().as_ref(),
            FileDropZone::TITLE_MULTIPLE
        );
        assert_eq!(
            multiple.resolved_button_text().as_ref(),
            FileDropZone::BUTTON_MULTIPLE
        );
    }
}
