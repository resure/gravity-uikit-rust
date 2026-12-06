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
//!   when any file matches, danger when none do).
//! * **"Select a file" uses the native picker**: GPUI has no hidden `<input type="file">`; the
//!   zone click calls `App::prompt_for_paths` (`PathPromptOptions`), and the returned paths go
//!   through the same accept/reject filter and `on_files` callback. The inner button is
//!   decorative, exactly like the `component="span"` button of the web component — the zone owns
//!   the click.
//! * The native picker applies `accept` after selection. MIME filters infer a type from the
//!   filename extension, using the system type registry on macOS for less common types.
//! * There is no `errorIcon` customisation in the SCSS other than an icon swap; both icons are
//!   configurable with [`FileDropZone::icon`] / [`FileDropZone::error_icon`].
//! * `aria-*`, `data-qa` and the CSS custom-property API are not part of GPUI.

use std::fmt;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, Entity, ExternalPaths, IntoElement, PathPromptOptions,
    RenderOnce, SharedString, Styled, Window, div, prelude::*,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::icons::{Icon, IconName as GravityIconName};
use crate::styling::{keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, spacing};
use crate::typography::{Text, TextColor, TextVariant};

mod mime;
pub use mime::for_path as mime_for_path;

/// The files produced by a drop or by the native file picker.
///
/// Mirrors the web `onUpdate(acceptedItems, rejectedItems)` contract.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DroppedFiles {
    /// Paths that passed the type filter and the configured file limit.
    pub accepted: Vec<PathBuf>,
    /// Paths rejected by the type filter or the single-file limit.
    pub rejected: Vec<PathBuf>,
}

impl DroppedFiles {
    /// Whether no paths were produced at all.
    pub fn is_empty(&self) -> bool {
        self.accepted.is_empty() && self.rejected.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileRejectionReason {
    InvalidType,
    TooManyFiles,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RejectedFile {
    pub path: PathBuf,
    pub reasons: Vec<FileRejectionReason>,
}

fn accepts_path(path: &Path, accept: &[SharedString]) -> bool {
    if accept.is_empty() {
        return true;
    }

    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_lowercase);
    if accept.iter().any(|token| {
        token.starts_with('.')
            && name
                .as_ref()
                .is_some_and(|name| name.ends_with(token.as_ref()))
    }) {
        return true;
    }

    let mut mime_tokens = accept
        .iter()
        .filter(|token| !token.starts_with('.'))
        .peekable();
    if mime_tokens.peek().is_none() {
        return false;
    }
    let Some(mime) = mime_for_path(path) else {
        return false;
    };
    mime_tokens.any(|token| {
        token.as_ref() == mime
            || token
                .strip_suffix("/*")
                .is_some_and(|prefix| mime.split_once('/').is_some_and(|(kind, _)| kind == prefix))
    })
}

/// Styled content for a custom drop-zone layout.
pub struct FileDropZoneParts {
    /// The configured icon when present.
    pub icon: Option<AnyElement>,
    /// The resolved title or error text.
    pub title: AnyElement,
    /// The optional secondary text.
    pub description: Option<AnyElement>,
    /// The decorative picker button. The drop zone handles activation.
    pub button: AnyElement,
}

type FilesHandler = Rc<dyn Fn(DroppedFiles, &mut App) + 'static>;
type RejectionHandler = Rc<dyn Fn(&[RejectedFile], &mut App) + 'static>;

struct Selection {
    accept: Vec<SharedString>,
    multiple: bool,
    on_files: Option<FilesHandler>,
    on_rejected: Option<RejectionHandler>,
}

impl Selection {
    fn validate(&self, paths: &[PathBuf]) -> (DroppedFiles, Vec<RejectedFile>) {
        let mut files = DroppedFiles::default();
        let mut rejections = Vec::new();
        for path in paths {
            let mut reasons = Vec::new();
            if !accepts_path(path, &self.accept) {
                reasons.push(FileRejectionReason::InvalidType);
            }
            if !self.multiple && !files.accepted.is_empty() {
                reasons.push(FileRejectionReason::TooManyFiles);
            }
            if reasons.is_empty() {
                files.accepted.push(path.clone());
            } else {
                files.rejected.push(path.clone());
                rejections.push(RejectedFile {
                    path: path.clone(),
                    reasons,
                });
            }
        }
        (files, rejections)
    }

    fn report(&self, paths: &[PathBuf], cx: &mut App) {
        let (files, rejections) = self.validate(paths);
        if !files.is_empty()
            && let Some(handler) = &self.on_files
        {
            handler(files, cx);
        }
        if !rejections.is_empty()
            && let Some(handler) = &self.on_rejected
        {
            handler(&rejections, cx);
        }
    }
}

#[derive(Default)]
struct PickerState {
    pending: bool,
    selection: Option<Rc<Selection>>,
}

type DropZoneLayout = Box<dyn FnOnce(FileDropZoneParts) -> AnyElement>;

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
    on_rejected: Option<RejectionHandler>,
    layout: Option<DropZoneLayout>,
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
            on_rejected: None,
            layout: None,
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

    /// Case-insensitive extensions, MIME types or wildcards such as `[".png", "image/*"]`.
    pub fn accept(mut self, types: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.accept = types
            .into_iter()
            .filter_map(|token| {
                let token = token.into();
                let token = token.trim().trim_start_matches('.').to_lowercase();
                if token.is_empty() {
                    return None;
                }
                Some(if token.contains('/') {
                    token.into()
                } else {
                    format!(".{token}").into()
                })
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

    pub fn on_rejected(mut self, handler: impl Fn(&[RejectedFile], &mut App) + 'static) -> Self {
        self.on_rejected = Some(Rc::new(handler));
        self
    }

    /// Replaces the centered layout with a composition of the styled drop-zone parts.
    pub fn layout<E: IntoElement>(
        mut self,
        layout: impl FnOnce(FileDropZoneParts) -> E + 'static,
    ) -> Self {
        self.layout = Some(Box::new(move |parts| layout(parts).into_any_element()));
        self
    }

    /// The title text for the current `multiple` value.
    fn resolved_title(&self) -> SharedString {
        self.title
            .clone()
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| {
                if self.multiple {
                    Self::TITLE_MULTIPLE.into()
                } else {
                    Self::TITLE_SINGLE.into()
                }
            })
    }

    /// The button label for the current `multiple` value.
    fn resolved_button_text(&self) -> SharedString {
        self.button_text
            .clone()
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| {
                if self.multiple {
                    Self::BUTTON_MULTIPLE.into()
                } else {
                    Self::BUTTON_SINGLE.into()
                }
            })
    }

    fn open_native_picker(picker: &Entity<PickerState>, cx: &mut App) {
        let multiple = picker.update(cx, |state, _| {
            if state.pending {
                return None;
            }
            let multiple = state.selection.as_ref()?.multiple;
            state.pending = true;
            Some(multiple)
        });
        let Some(multiple) = multiple else {
            return;
        };
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple,
            prompt: Some(if multiple {
                Self::BUTTON_MULTIPLE.into()
            } else {
                Self::BUTTON_SINGLE.into()
            }),
        });
        let picker = picker.downgrade();
        cx.spawn(async move |cx| {
            let result = receiver.await;
            let _ = cx.update(|cx| {
                let Ok(selection) = picker.update(cx, |state, _| {
                    state.pending = false;
                    state.selection.clone()
                }) else {
                    return;
                };
                if let (Some(selection), Ok(Ok(Some(paths)))) = (selection, result) {
                    selection.report(&paths, cx);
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
        let error_message = self.error_message.as_ref().filter(|text| !text.is_empty());
        let has_error = error_message.is_some() || self.invalid;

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
        let icon_color = if self.disabled {
            theme.color.text_hint
        } else if has_error {
            theme.color.text_danger
        } else {
            theme.color.text_info
        };
        let icon = if has_error {
            self.error_icon
        } else {
            self.icon
        };
        let parts = FileDropZoneParts {
            icon: icon.map(|icon| {
                div()
                    .flex_shrink_0()
                    .mb(spacing::X1)
                    .child(Icon::new(icon).size_16().color(icon_color))
                    .into_any_element()
            }),
            title: Text::new(
                error_message
                    .cloned()
                    .unwrap_or_else(|| self.resolved_title()),
            )
            .variant(TextVariant::Subheader1)
            .into_any_element(),
            description: self
                .description
                .as_ref()
                .filter(|text| !text.is_empty())
                .map(|text| {
                    Text::new(text.clone())
                        .color(TextColor::Secondary)
                        .into_any_element()
                }),
            button: Button::new(format!("{}-button", self.id))
                .label(self.resolved_button_text())
                .view(ButtonView::Normal)
                .size(ButtonSize::M)
                .focusable(false)
                .into_any_element(),
        };
        let content = if let Some(layout) = self.layout {
            layout(parts)
        } else {
            v_flex()
                .items_center()
                .justify_center()
                .text_center()
                .children(parts.icon)
                .child(parts.title)
                .children(parts.description)
                .child(div().mt(spacing::X3).child(parts.button))
                .into_any_element()
        };
        let zone = div()
            .id(element_id.clone())
            .relative()
            .p(spacing::X4)
            .border_1()
            .border_dashed()
            .border_color(border_color)
            .rounded(theme.radius.l)
            .bg(theme.color.base_background)
            .child(content);

        let picker = window.use_keyed_state(ElementId::NamedInteger(self.id, 1), cx, |_, _| {
            PickerState::default()
        });
        let selection = (!self.disabled).then(|| {
            Rc::new(Selection {
                accept: self.accept,
                multiple: self.multiple,
                on_files: self.on_files,
                on_rejected: self.on_rejected,
            })
        });
        picker.update(cx, |state, _| state.selection.clone_from(&selection));

        let Some(selection) = selection else {
            return zone
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .occlude()
                        .cursor(CursorStyle::OperationNotAllowed),
                )
                .into_any_element();
        };

        let focus = keyed_focus_handle(element_id, window, cx).0.tab_stop(true);
        let keyboard_picker = picker.clone();
        let drag_selection = selection.clone();
        zone.track_focus(&focus)
            .cursor_pointer()
            .hover(move |zone| zone.border_color(hover_border))
            .focus(move |zone| zone.border_color(theme.color.line_info))
            .on_key_down(move |event, window, cx| {
                if !matches!(event.keystroke.key.as_str(), "enter" | "space")
                    || event.keystroke.modifiers != Default::default()
                {
                    return;
                }
                window.prevent_default();
                cx.stop_propagation();
                if !event.is_held {
                    Self::open_native_picker(&keyboard_picker, cx);
                }
            })
            .on_click(move |event, _, cx| {
                if !event.is_keyboard() {
                    Self::open_native_picker(&picker, cx);
                }
            })
            .drag_over::<ExternalPaths>(move |style, paths, _, _| {
                if paths
                    .paths()
                    .iter()
                    .any(|path| accepts_path(path, &drag_selection.accept))
                {
                    style
                        .bg(theme.color.base_info_light)
                        .border_color(hover_border)
                } else {
                    style
                        .bg(theme.color.base_danger_light)
                        .border_color(theme.color.line_danger)
                }
            })
            .on_drop::<ExternalPaths>(move |paths, _, cx| {
                selection.report(paths.paths(), cx);
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(value: &str) -> PathBuf {
        PathBuf::from(value)
    }

    fn validate(
        paths: &[PathBuf],
        accept: &[SharedString],
        multiple: bool,
    ) -> (DroppedFiles, Vec<RejectedFile>) {
        Selection {
            accept: accept.to_vec(),
            multiple,
            on_files: None,
            on_rejected: None,
        }
        .validate(paths)
    }

    #[test]
    fn accept_filter_partitions_paths() {
        let accept = FileDropZone::new("test").accept(["png", "jpg"]).accept;
        let (files, _) = validate(
            &[
                path("/tmp/a.png"),
                path("/tmp/b.PNG"),
                path("/tmp/c.txt"),
                path("/tmp/d"),
                path("/tmp/e.jpg"),
            ],
            &accept,
            true,
        );
        assert_eq!(files.accepted.len(), 3);
        assert_eq!(files.rejected.len(), 2);
    }

    #[test]
    fn empty_accept_accepts_everything() {
        let (files, _) = validate(&[path("/tmp/a"), path("/tmp/b.txt")], &[], true);
        assert_eq!(files.accepted.len(), 2);
        assert!(files.rejected.is_empty());
        assert!(!files.is_empty());
    }

    #[test]
    fn single_file_drop_takes_the_first_accepted_path() {
        let zone = FileDropZone::new("test").accept(["  .TAR.GZ ", ""]);
        let (files, _) = validate(
            &[
                path("notes.txt"),
                path("first.TAR.GZ"),
                path("second.tar.gz"),
            ],
            &zone.accept,
            false,
        );
        assert_eq!(files.accepted, [path("first.TAR.GZ")]);
        assert_eq!(files.rejected, [path("notes.txt"), path("second.tar.gz")]);
    }

    #[test]
    fn mime_filters_and_combined_rejection_reasons() {
        use FileRejectionReason::{InvalidType, TooManyFiles};

        let zone = FileDropZone::new("test").accept([" IMAGE/* ", "application/pdf", ".csv"]);
        let (files, rejections) = validate(
            &[
                path("invalid.txt"),
                path("image.PNG"),
                path("another.pdf"),
                path("wrong.zip"),
                path("last.csv"),
            ],
            &zone.accept,
            false,
        );
        assert_eq!(files.accepted, [path("image.PNG")]);
        assert_eq!(
            files.rejected,
            [
                path("invalid.txt"),
                path("another.pdf"),
                path("wrong.zip"),
                path("last.csv")
            ]
        );
        assert_eq!(
            rejections
                .into_iter()
                .map(|file| file.reasons)
                .collect::<Vec<_>>(),
            [
                vec![InvalidType],
                vec![TooManyFiles],
                vec![InvalidType, TooManyFiles],
                vec![TooManyFiles]
            ],
        );
    }

    #[test]
    fn mime_filter_accepts_heic_and_rejects_unknown_extensions() {
        let zone = FileDropZone::new("test").accept(["image/heic"]);
        assert!(accepts_path(Path::new("photo.HEIC"), &zone.accept));
        assert!(!accepts_path(
            Path::new("photo.unknownextension"),
            &zone.accept
        ));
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
