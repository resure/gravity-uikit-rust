//! Gravity [`FilePreview`] — a compact preview card for a single file.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/FilePreview/`: `FilePreview.tsx` +
//! `FilePreview.scss` (CSS block `.g-file-preview` with its `__card`, `__icon`, `__image`,
//! `__name`, `__description` and `__actions-panel` elements), the desktop
//! `FilePreviewActions/DesktopActionsMenu` (`.g-file-preview-actions-desktop`), the `types.ts`
//! `FileType` / `FilePreviewAction` models and the `utils.ts` MIME → file-type map.
//!
//! The card mirrors Gravity 1:1: a 120px-wide preview with a 96×64 thumbnail (an image when one
//! is available, otherwise a 40×40 file-type icon box), the file name and an optional
//! description under it, the two views (`default` / compact 48×48), the `selected` outline, the
//! clickable/focusable card and the row of raised circular action buttons that appears at the
//! top-right corner. Desktop actions can open a URL. Mobile sheet actions use their click handlers.
//!
//! # File types
//!
//! The web component receives a browser [`File`](https://developer.mozilla.org/en-US/docs/Web/API/File)
//! and reads its MIME type. Desktop callers usually only have a path or a name, so
//! [`FileType::from_file_name`] derives the type from the file name extension (a superset of
//! Gravity's map) while [`FilePreview::file_type`] overrides it. [`FileType::from_type_name`]
//! still mirrors `getFileType(fileType)` exactly for callers that do have a MIME string.
//!
//! # Deviations from the web component
//!
//! * Native file paths load through GPUI. HTTP(S) image URLs use the application's
//!   configured GPUI HTTP client. Inline data URLs and HTTP responses support raster images
//!   up to 8 MiB of source data and fall back to the file icon on failure.
//! * [`FilePreview::mobile`] overrides the scoped setting for the mobile ellipsis trigger
//!   and bottom sheet.
//! * Clickable cards activate on Enter/Space keydown and use the Gravity keyboard focus color.
//!   Hover and keyboard focus reveal the actions, and selected cards keep their unhighlighted
//!   background.
//! * `title` attributes on the name/description become GPUI tooltips; `className`, `data-qa`,
//!   `aria-*` and `role` have no GPUI equivalent.
//! * The `--_-box-shadow` custom property set by `.g-file-preview__card:hover` is not used by
//!   any rule in v8.3.0 (dead custom property), so hovered cards paint no shadow.
//! * Raster thumbnails use a rounded center crop matching `object-fit: cover`.
//!
//! # Extensions (not part of Gravity v8.3.0)
//!
//! * [`FilePreviewImage`] exposes the thumbnail block on its own and adds explicit
//!   [`FilePreviewImageState::Loading`] / [`FilePreviewImageState::Error`] states. Gravity only
//!   had a localized “Failed to load image” label inside the mobile full-screen preview that was
//!   removed in v8.2; the port paints a Gravity-token placeholder (a spool for loading, a
//!   danger-tinted icon for errors) so callers do not need a locale for it.
//! * [`FilePreview::actions_visible`] forces the action panel to stay visible, which is useful
//!   for always-visible desktop toolbars and for screenshots.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{FilePreview, FilePreviewAction, FileType, IconName};
//! # fn build() -> impl gpui::IntoElement {
//! FilePreview::new("report", "quarterly-report.pdf")
//!     .file_type(FileType::Pdf)
//!     .description("Q4 2026")
//!     .on_click(|_, _, _| {})
//!     .action(
//!         FilePreviewAction::new("open", "Open", IconName::ArrowUpRightFromSquare)
//!             .href("https://example.com/quarterly-report.pdf"),
//!     )
//!     .action(FilePreviewAction::new("delete", "Delete", IconName::TrashBin))
//! # }
//! ```

use std::cell::Cell;
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    App, Bounds, ClickEvent, Div, ElementId, Entity, FocusHandle, Hsla, InteractiveElement,
    IntoElement, KeyboardButton, KeyboardClickEvent, ParentElement, Pixels, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, TextAlign, Window, canvas, div, prelude::*,
    px,
};

use crate::components::button::{Button, ButtonIcon, ButtonPin, ButtonSize, ButtonView};
use crate::components::loading::Spinner;
use crate::components::raster_image::{RasterSource, RoundedCover};
use crate::components::tooltip::{ActionTooltip, Tooltip};
use crate::icons::{Icon, IconName};
use crate::styling::{keyboard_focus_ring, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, direction, is_mobile, spacing};
use crate::typography::{Text, TextColor};

#[path = "file_preview/mobile_actions.rs"]
mod mobile_actions;

/// Card width of the default view (`$cardWidth`).
const CARD_WIDTH: Pixels = px(120.0);
/// Side of the compact view (`$compactCardWidth`).
const COMPACT_CARD_SIZE: Pixels = px(48.0);
/// Root border radius (`--_-border-radius`).
const CARD_RADIUS: Pixels = px(8.0);
/// Vertical card padding (`$verticalCardPadding`).
const CARD_PADDING_Y: Pixels = px(4.0);
/// Horizontal card padding (`$horizontalCardPadding`).
const CARD_PADDING_X: Pixels = px(10.0);
/// Width of the name/description text: the card content width (`$cardWidth` minus the horizontal
/// padding), which the web component sets with `width: 100%` on the text block.
const TEXT_WIDTH: Pixels = px(100.0);
/// `margin-block-start` of the file name (`.g-file-preview__name`).
const NAME_MARGIN_TOP: Pixels = px(4.0);
/// Thumbnail width (`$imagePreviewWidth`).
const IMAGE_WIDTH: Pixels = px(96.0);
/// Thumbnail height (`$imagePreviewHeight`).
const IMAGE_HEIGHT: Pixels = px(64.0);
/// File-type icon box (`.g-file-preview__icon`).
const ICON_BOX: Pixels = px(40.0);
/// File-type icon corner radius (`--_-icon-border-radius`).
const ICON_RADIUS: Pixels = px(4.0);
/// Glyph size of the file-type icon.
const ICON_SIZE: Pixels = px(20.0);
/// The actions panel overhangs the card by half a button on the top and inline-end edges
/// (`DesktopActionsMenu.scss`: `inset-block-start`/`inset-inline-end: -12px`).
const ACTION_OFFSET: Pixels = px(12.0);

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// The file type of a preview, mirroring Gravity's `FileType`.
///
/// The type decides the icon and the icon-box colour, exactly like the `FILE_ICON` map and the
/// `.g-file-preview__icon_type_*` modifiers of `FilePreview`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FileType {
    /// Unknown type: the neutral `FileQuestion` icon (default).
    #[default]
    Default,
    /// A picture (`image`).
    Image,
    /// A video (`video`).
    Video,
    /// Source code or a markup/config file (`code`).
    Code,
    /// A compressed archive (`archive`).
    Archive,
    /// A music file (`music`); the coloured icon-box variant.
    Music,
    /// An audio file (`audio`); uses the neutral icon-box, as in the SCSS.
    Audio,
    /// A text/document file (`text`).
    Text,
    /// A PDF (`pdf`).
    Pdf,
    /// A spreadsheet (`table`).
    Table,
}

impl FileType {
    /// All types in Gravity's `FILE_TYPES` order.
    pub const ALL: [FileType; 10] = [
        Self::Default,
        Self::Image,
        Self::Video,
        Self::Code,
        Self::Archive,
        Self::Music,
        Self::Audio,
        Self::Text,
        Self::Pdf,
        Self::Table,
    ];

    /// The Gravity name, e.g. `"image"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Image => "image",
            Self::Video => "video",
            Self::Code => "code",
            Self::Archive => "archive",
            Self::Music => "music",
            Self::Audio => "audio",
            Self::Text => "text",
            Self::Pdf => "pdf",
            Self::Table => "table",
        }
    }

    /// The icon shown in the icon box (`FILE_ICON` in `FilePreview.tsx`).
    pub const fn icon(self) -> IconName {
        match self {
            Self::Default => IconName::FileQuestion,
            Self::Image => IconName::Picture,
            Self::Video => IconName::Filmstrip,
            Self::Code => IconName::Code,
            Self::Archive => IconName::FileZipper,
            Self::Music | Self::Audio => IconName::MusicNote,
            Self::Text => IconName::TextAlignLeft,
            Self::Pdf => IconName::LogoAcrobat,
            Self::Table => IconName::LayoutHeaderCellsLarge,
        }
    }

    /// The background of the 40×40 icon box (`background-color` of `.g-file-preview__icon`,
    /// including the `_type_*` modifiers; `audio` deliberately keeps the neutral colour).
    pub fn icon_background(self, theme: &Theme) -> Hsla {
        let c = &theme.color;
        match self {
            Self::Image | Self::Video | Self::Code | Self::Archive | Self::Music => {
                c.base_misc_heavy.into()
            }
            Self::Text => c.base_info_heavy.into(),
            Self::Pdf => c.base_danger_medium.into(),
            Self::Table => c.base_positive_medium.into(),
            Self::Default | Self::Audio => c.base_generic_medium.into(),
        }
    }

    /// Resolves Gravity's `getFileType(fileType)` for a MIME string (or one of the plain
    /// `FileType` names).
    ///
    /// Mirrors `utils.ts` step by step: an exact type name wins, then the MIME top-level type
    /// (`image/*` → `image`), then the `APPLICATION_MIME_TO_TYPE` table, then `default`.
    pub fn from_type_name(file_type: &str) -> Self {
        let file_type = file_type.trim().to_ascii_lowercase();
        if let Some(file_type) = Self::from_name(&file_type) {
            return file_type;
        }
        let top_level = file_type.split('/').next().unwrap_or_default();
        if let Some(file_type) = Self::from_name(top_level) {
            return file_type;
        }
        Self::mime_application(&file_type).unwrap_or_default()
    }

    /// Derives the type from a file name extension (desktop adaptation, see the module docs).
    ///
    /// Only the part after the last `.` is considered; names without an extension are
    /// [`FileType::Default`]. The extension table follows Gravity's MIME map and extends it with
    /// the common extensions of each category.
    pub fn from_file_name(file_name: &str) -> Self {
        let extension = file_name
            .rsplit_once('.')
            .map(|(_, extension)| extension.to_ascii_lowercase())
            .unwrap_or_default();
        match extension.as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "ico" | "avif" | "tif"
            | "tiff" | "heic" | "heif" => Self::Image,
            "mp4" | "webm" | "mov" | "avi" | "mkv" | "m4v" | "wmv" | "flv" | "ogv" | "mpeg"
            | "mpg" => Self::Video,
            "rs" | "js" | "mjs" | "cjs" | "ts" | "tsx" | "jsx" | "json" | "jsonc" | "html"
            | "htm" | "xhtml" | "xml" | "css" | "scss" | "sass" | "less" | "php" | "java"
            | "jar" | "py" | "rb" | "go" | "c" | "h" | "cc" | "cpp" | "hpp" | "cs" | "swift"
            | "kt" | "kts" | "sh" | "bash" | "zsh" | "fish" | "ps1" | "bat" | "yml" | "yaml"
            | "toml" | "ini" | "cfg" | "conf" | "sql" | "graphql" | "gql" | "vue" | "svelte"
            | "exe" | "dll" | "bin" | "dmg" | "app" => Self::Code,
            "zip" | "rar" | "tar" | "gz" | "tgz" | "7z" | "bz2" | "xz" | "lz" | "lzma" | "jarz"
            | "iso" => Self::Archive,
            "mp3" | "wav" | "ogg" | "flac" | "aac" | "m4a" | "opus" | "wma" | "aiff" | "mid"
            | "midi" | "amr" => Self::Audio,
            "txt" | "md" | "markdown" | "rst" | "log" | "doc" | "docx" | "rtf" | "odt"
            | "pages" | "tex" => Self::Text,
            "pdf" => Self::Pdf,
            "csv" | "tsv" | "xls" | "xlsx" | "ods" | "numbers" => Self::Table,
            _ => Self::Default,
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|file_type| file_type.name() == name)
    }

    /// The `APPLICATION_MIME_TO_TYPE` table of `utils.ts`.
    fn mime_application(mime: &str) -> Option<Self> {
        Some(match mime {
            "application/x-compressed"
            | "application/x-gzip"
            | "application/x-rar"
            | "application/rar"
            | "application/x-rar-compressed"
            | "application/x-tar"
            | "application/x-gzip-compressed"
            | "application/x-zip"
            | "application/zip"
            | "application/x-zip-compressed"
            | "application/s-compressed"
            | "multipart/x-zip" => Self::Archive,
            "application/x-troff-msvideo" => Self::Video,
            "application/macbinary"
            | "application/mac-binary"
            | "application/x-binary"
            | "application/x-macbinary"
            | "application/x-msdownload"
            | "application/java-archive"
            | "application/x-java-application"
            | "application/x-jar"
            | "application/x-javascript"
            | "application/json"
            | "application/x-httpd-php"
            | "application/php"
            | "application/x-php"
            | "application/x-httpd-php-source"
            | "application/xhtml+xml"
            | "application/xml" => Self::Code,
            "application/bmp"
            | "application/x-bmp"
            | "application/x-win-bitmap"
            | "application/vnd.msexcel" => Self::Image,
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            | "application/msword" => Self::Text,
            "application/ogg" => Self::Audio,
            "application/pdf" | "application/octet-stream" => Self::Pdf,
            "application/excel"
            | "application/msexcel"
            | "application/x-msexcel"
            | "application/x-ms-excel"
            | "application/x-excel"
            | "application/x-dos_ms_excel"
            | "application/xls"
            | "application/x-xls"
            | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            | "application/vnd.ms-excel" => Self::Table,
            _ => return None,
        })
    }
}

/// The source of an image preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilePreviewImageSource {
    /// A local image file, decoded by GPUI's own `img()` element (no extra dependency).
    Path(PathBuf),
    /// An HTTP(S) or inline raster data URL (Gravity `imageSrc`).
    Url(SharedString),
}

impl From<PathBuf> for FilePreviewImageSource {
    fn from(path: PathBuf) -> Self {
        Self::Path(path)
    }
}

impl From<&std::path::Path> for FilePreviewImageSource {
    fn from(path: &std::path::Path) -> Self {
        Self::Path(path.to_path_buf())
    }
}

impl From<&str> for FilePreviewImageSource {
    fn from(url: &str) -> Self {
        Self::Url(url.to_string().into())
    }
}

impl From<String> for FilePreviewImageSource {
    fn from(url: String) -> Self {
        Self::Url(url.into())
    }
}

impl From<SharedString> for FilePreviewImageSource {
    fn from(url: SharedString) -> Self {
        Self::Url(url)
    }
}

/// The state of an image preview (extension, see [`FilePreviewImage`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FilePreviewImageState {
    /// The image (or the file-type placeholder when there is no image) is shown.
    #[default]
    Ready,
    /// The image is still loading: the thumbnail box shows a rotating [`Spinner`].
    Loading,
    /// The image could not be loaded: the thumbnail box shows a danger-tinted warning icon.
    Error,
}

/// The view mode of a [`FilePreview`], mirroring Gravity's `view` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FilePreviewView {
    /// Thumbnail + file name + optional description (default).
    #[default]
    Default,
    /// A 48×48 tile with only the thumbnail (`view="compact"`).
    Compact,
}

impl FilePreviewView {
    /// The Gravity CSS name, e.g. `"compact"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Compact => "compact",
        }
    }
}

/// One action in the [`FilePreviewActions`] panel, mirroring Gravity's `FilePreviewAction`.
pub struct FilePreviewAction {
    id: SharedString,
    title: SharedString,
    icon: ButtonIcon,
    disabled: bool,
    tooltip: bool,
    href: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl FilePreviewAction {
    /// An action with an id (used for the button element id and focus tracking), the tooltip /
    /// accessible title and an icon.
    ///
    /// The icon is a [`ButtonIcon`], so `IconName` and [`Icon`] convert into it automatically.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        icon: impl Into<ButtonIcon>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: icon.into(),
            disabled: false,
            tooltip: true,
            href: None,
            on_click: None,
        }
    }

    /// The URL opened by the desktop action (Gravity `href`).
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        let href = href.into();
        self.href = (!href.is_empty()).then_some(href);
        self
    }

    /// The click handler (Gravity `onClick`).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Disables the action: it renders the disabled button and ignores clicks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the Gravity `ActionTooltip` with `FilePreviewAction::title` is shown (default
    /// `true`; set to `false` for the `tooltipExtraProps.disabled` story).
    pub fn tooltip(mut self, tooltip: bool) -> Self {
        self.tooltip = tooltip;
        self
    }
}

impl fmt::Debug for FilePreviewAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilePreviewAction")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("disabled", &self.disabled)
            .field("tooltip", &self.tooltip)
            .finish_non_exhaustive()
    }
}

/// The thumbnail block of a [`FilePreview`]: an image if one is available, otherwise Gravity's
/// 40×40 file-type icon box.
///
/// In the web component this is the pair of `.g-file-preview__image-container` /
/// `.g-file-preview__icon-container` elements. It is exposed here so the same thumbnail can be
/// used in custom cards and rows, and as the extension point for the explicit loading/error
/// states (see the module docs).
#[derive(Clone, Debug, IntoElement)]
pub struct FilePreviewImage {
    id: SharedString,
    file_type: FileType,
    source: Option<FilePreviewImageSource>,
    state: FilePreviewImageState,
    compact: bool,
}

impl FilePreviewImage {
    /// A thumbnail for `file_type`; without a source it renders the file-type icon placeholder.
    pub fn new(id: impl Into<SharedString>, file_type: FileType) -> Self {
        Self {
            id: id.into(),
            file_type,
            source: None,
            state: FilePreviewImageState::Ready,
            compact: false,
        }
    }

    /// The local path, HTTP(S) URL, or inline raster data URL for the thumbnail.
    pub fn source(mut self, source: impl Into<FilePreviewImageSource>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// The image state (extension): `ready`, `loading` or `error`.
    pub fn state(mut self, state: FilePreviewImageState) -> Self {
        self.state = state;
        self
    }

    /// Renders the thumbnail as a full-size tile (the `view="compact"` geometry).
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// The 40×40 icon box (`.g-file-preview__icon`).
    fn icon_box(&self, theme: &Theme) -> Div {
        let mut icon_box = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .rounded(ICON_RADIUS);
        if self.compact {
            icon_box = icon_box.w_full().h_full();
        } else {
            icon_box = icon_box.w(ICON_BOX).h(ICON_BOX);
        }
        match self.state {
            FilePreviewImageState::Ready => {
                icon_box.bg(self.file_type.icon_background(theme)).child(
                    Icon::new(self.file_type.icon())
                        .size(ICON_SIZE)
                        .color(theme.color.base_background),
                )
            }
            FilePreviewImageState::Loading => {
                // Extension: Gravity has no loading skin for the thumbnail, reuse the spinner of
                // the loader family on the file-type background.
                let spinner = Spinner::new(px(16.0), theme.color.base_background)
                    .id(ElementId::Name(format!("{}-spinner", self.id).into()))
                    .animated();
                icon_box
                    .bg(self.file_type.icon_background(theme))
                    .child(spinner)
            }
            FilePreviewImageState::Error => {
                // Extension: Gravity's removed mobile full-screen preview showed a localized
                // “Failed to load image” label; paint a danger-tinted warning icon instead.
                icon_box.bg(theme.color.base_danger_light).child(
                    Icon::new(IconName::CircleExclamation)
                        .size(ICON_SIZE)
                        .color(theme.color.text_danger),
                )
            }
        }
    }
}

impl RenderOnce for FilePreviewImage {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let theme = &theme;

        let mut container = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0();
        if self.compact {
            container = container.w_full().h_full();
        } else {
            container = container.w(IMAGE_WIDTH).h(IMAGE_HEIGHT);
        }

        let source = match (&self.state, &self.source) {
            (FilePreviewImageState::Ready, Some(FilePreviewImageSource::Path(path))) => {
                Some(RasterSource::Path(path.clone()))
            }
            (FilePreviewImageState::Ready, Some(FilePreviewImageSource::Url(url))) => {
                RasterSource::url(url)
            }
            _ => None,
        };

        if let Some(source) = source {
            container.rounded(ICON_RADIUS).overflow_hidden().child(
                div()
                    .id(ElementId::Name(self.id.clone()))
                    .absolute()
                    .inset_0()
                    .size_full()
                    .child(RoundedCover {
                        source,
                        radius: ICON_RADIUS,
                        fallback: div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(self.icon_box(theme))
                            .into_any_element(),
                    }),
            )
        } else {
            container.child(self.icon_box(theme))
        }
    }
}

/// The row of circular action buttons of a [`FilePreview`], mirroring Gravity's desktop
/// `FilePreviewActions/DesktopActionsMenu` (`.g-file-preview-actions-desktop`).
///
/// The panel is absolutely positioned at the top-end corner of the preview, overhanging it by
/// half a button (12px on each side), with a 4px gap between the buttons. It is hidden until the
/// preview is hovered or one of the buttons is focused; [`FilePreviewActions::visible`] forces it
/// open (used by [`FilePreview::actions_visible`] and for screenshots).
#[derive(IntoElement)]
pub struct FilePreviewActions {
    id: SharedString,
    actions: Vec<FilePreviewAction>,
    visible: bool,
    preview_group: Option<SharedString>,
    preview_hover: Option<Entity<bool>>,
}

impl FilePreviewActions {
    /// The actions panel of the preview `id`.
    pub fn new(
        id: impl Into<SharedString>,
        actions: impl IntoIterator<Item = FilePreviewAction>,
    ) -> Self {
        Self {
            id: id.into(),
            actions: actions.into_iter().collect(),
            visible: false,
            preview_group: None,
            preview_hover: None,
        }
    }

    /// Forces the panel to stay visible, even without hover or focus.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    fn focus_handles(&self, window: &mut Window, cx: &mut App) -> Vec<FocusHandle> {
        self.actions
            .iter()
            .map(|action| {
                let id = ElementId::Name(format!("{}-action-{}", self.id, action.id).into());
                keyed_focus_handle(id, window, cx).0
            })
            .collect()
    }

    fn has_focus(&self, handles: &[FocusHandle], window: &Window) -> bool {
        self.actions
            .iter()
            .zip(handles)
            .any(|(action, focus)| !action.disabled && focus.is_focused(window))
    }
}

impl fmt::Debug for FilePreviewActions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilePreviewActions")
            .field("id", &self.id)
            .field("actions", &self.actions)
            .field("visible", &self.visible)
            .finish_non_exhaustive()
    }
}

impl FilePreviewActions {
    fn panel(self, handles: Vec<FocusHandle>, window: &Window, cx: &App) -> impl IntoElement {
        let shown = self.visible || self.has_focus(&handles, window);
        let rtl = direction(cx).is_rtl();
        let Self {
            id,
            actions,
            preview_group,
            preview_hover,
            ..
        } = self;

        let buttons = actions.into_iter().zip(handles).map(|(action, focus)| {
            let FilePreviewAction {
                id: action_id,
                title,
                icon,
                disabled,
                tooltip,
                href,
                on_click,
            } = action;
            let button = Button::new(format!("{id}-action-{action_id}-button"))
                .view(ButtonView::Raised)
                .pin(ButtonPin::CircleCircle)
                .size(ButtonSize::S)
                .start_icon(icon)
                .with_focus_handle(focus)
                .disabled(disabled)
                .when_some(href, Button::href)
                .when_some(on_click, |button, handler| {
                    button.on_click(move |event, window, cx| handler(event, window, cx))
                });
            if tooltip {
                ActionTooltip::new(title)
                    .trigger(format!("{id}-action-{action_id}-tooltip"), button)
                    .into_any_element()
            } else {
                button.into_any_element()
            }
        });

        let mut panel = div()
            .id(ElementId::Name(format!("{id}-actions").into()))
            .absolute()
            .top(-ACTION_OFFSET)
            .flex()
            .flex_row()
            .when_else(
                rtl,
                |panel| panel.left(-ACTION_OFFSET).flex_row_reverse(),
                |panel| panel.right(-ACTION_OFFSET),
            )
            .items_center()
            .gap(spacing::X1)
            .when_some(preview_hover, |panel, hovered| {
                panel.on_hover(move |value, _, cx| {
                    hovered.update(cx, |hovered, cx| {
                        *hovered = *value;
                        cx.notify();
                    });
                })
            })
            .children(buttons);
        if !shown {
            panel = panel
                .opacity(0.0)
                .hover(|style| style.opacity(1.0))
                .when_some(preview_group, |panel, group| {
                    panel.group_hover(group, |style| style.opacity(1.0))
                });
        }

        panel
    }
}

impl RenderOnce for FilePreviewActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handles = self.focus_handles(window, cx);
        self.panel(handles, window, cx)
    }
}

/// A Gravity file preview card.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{FilePreview, FileType};
/// # fn build() -> impl gpui::IntoElement {
/// FilePreview::new("plan", "roadmap.md")
///     .description("Updated yesterday")
///     .on_click(|_, _, _| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct FilePreview {
    id: SharedString,
    file_name: SharedString,
    file_type: Option<FileType>,
    description: Option<SharedString>,
    image: Option<FilePreviewImageSource>,
    image_state: FilePreviewImageState,
    selected: bool,
    view: FilePreviewView,
    actions: Vec<FilePreviewAction>,
    actions_visible: bool,
    mobile: Option<bool>,
    on_click: Option<ClickHandler>,
}

impl FilePreview {
    /// A preview card for `file_name` with the given id (used for element ids and focus
    /// tracking). The file type is derived from the name extension until
    /// [`FilePreview::file_type`] overrides it.
    pub fn new(id: impl Into<SharedString>, file_name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            file_name: file_name.into(),
            file_type: None,
            description: None,
            image: None,
            image_state: FilePreviewImageState::Ready,
            selected: false,
            view: FilePreviewView::Default,
            actions: Vec::new(),
            actions_visible: false,
            mobile: None,
            on_click: None,
        }
    }

    /// Overrides the file type detected from the file name extension (Gravity's `file.type`).
    pub fn file_type(mut self, file_type: FileType) -> Self {
        self.file_type = Some(file_type);
        self
    }

    /// The description shown under the file name (Gravity `description`).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A local image preview (Gravity `imageSrc`), decoded by GPUI's `img()` element.
    pub fn image_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.image = Some(FilePreviewImageSource::Path(path.into()));
        self
    }

    /// An HTTP(S) or inline raster data URL (Gravity `imageSrc`).
    ///
    /// HTTP(S) uses the GPUI application's configured HTTP client, including its redirect and
    /// authentication policies. Invalid or unsupported sources and failed requests show the
    /// file icon. Use [`Self::image_path`] for local files.
    pub fn image_url(mut self, url: impl Into<SharedString>) -> Self {
        self.image = Some(FilePreviewImageSource::Url(url.into()));
        self
    }

    /// The explicit image state (extension): `ready`, `loading` or `error`.
    pub fn image_state(mut self, state: FilePreviewImageState) -> Self {
        self.image_state = state;
        self
    }

    /// The selected state (`selected`), painted as a 1px brand outline.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// The view mode (Gravity `view`).
    pub fn view(mut self, view: FilePreviewView) -> Self {
        self.view = view;
        self
    }

    /// Adds one action button to the actions panel (Gravity `actions`).
    pub fn action(mut self, action: FilePreviewAction) -> Self {
        self.actions.push(action);
        self
    }

    /// Adds several action buttons (Gravity `actions`).
    pub fn actions(mut self, actions: impl IntoIterator<Item = FilePreviewAction>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// Keeps the actions panel visible (extension, used for always-visible actions).
    pub fn actions_visible(mut self, actions_visible: bool) -> Self {
        self.actions_visible = actions_visible;
        self
    }

    /// Uses the mobile ellipsis and bottom sheet for actions in the default view.
    pub fn mobile(mut self, mobile: bool) -> Self {
        self.mobile = Some(mobile);
        self
    }

    /// The card click handler (Gravity `onClick`). A clickable card is keyboard focusable and is
    /// activated with Enter/Space.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl fmt::Debug for FilePreview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilePreview")
            .field("id", &self.id)
            .field("file_name", &self.file_name)
            .field("file_type", &self.file_type)
            .field("description", &self.description)
            .field("image", &self.image)
            .field("image_state", &self.image_state)
            .field("selected", &self.selected)
            .field("view", &self.view)
            .field("actions", &self.actions)
            .field("actions_visible", &self.actions_visible)
            .field("mobile", &self.mobile)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for FilePreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let theme = &theme;
        let Self {
            id,
            file_name,
            file_type,
            description,
            image,
            image_state,
            selected,
            view,
            actions,
            actions_visible,
            mobile,
            on_click,
        } = self;

        let mobile = mobile.unwrap_or_else(|| is_mobile(cx));
        let file_type = file_type.unwrap_or_else(|| FileType::from_file_name(file_name.as_ref()));
        let compact = view == FilePreviewView::Compact;
        let clickable = on_click.is_some();
        // `view="compact"` does not accept actions in Gravity's types, and the SCSS hides the
        // text there.
        let has_actions = !compact && !actions.is_empty();
        // `.g-file-preview__card_hoverable`: a selected card does not highlight on hover.
        let hoverable = !mobile && !selected && (clickable || has_actions);
        let hover_background = theme.color.base_simple_hover;
        let preview_group: SharedString = format!("{id}-preview").into();
        let preview_id = ElementId::Name(preview_group.clone());
        let element_id = ElementId::Name(id.clone());
        let card_focus = clickable.then(|| {
            keyed_focus_handle(element_id.clone(), window, cx)
                .0
                .tab_stop(true)
        });
        let (desktop_actions, mobile_actions) = if !has_actions {
            (None, None)
        } else if mobile {
            let menu = mobile_actions::menu(
                &id,
                file_name.clone(),
                actions,
                image.is_some() && image_state == FilePreviewImageState::Ready,
                window,
                cx,
            );
            (None, Some(menu))
        } else {
            let mut panel = FilePreviewActions::new(id.clone(), actions).visible(actions_visible);
            panel.preview_group = Some(preview_group.clone());
            panel.preview_hover = Some(window.use_keyed_state(
                ElementId::NamedInteger(id.clone(), 0),
                cx,
                |_, _| false,
            ));
            let handles = panel.focus_handles(window, cx);
            (Some((panel, handles)), None)
        };
        let card_focused = card_focus
            .as_ref()
            .is_some_and(|focus| focus.is_focused(window));
        let focus_within = card_focused
            || desktop_actions
                .as_ref()
                .is_some_and(|(panel, handles)| panel.has_focus(handles, window));
        let actions_hovered = desktop_actions
            .as_ref()
            .and_then(|(panel, _)| panel.preview_hover.as_ref())
            .is_some_and(|hovered| *hovered.read(cx));
        let mut card = v_flex()
            .id(element_id.clone())
            .relative()
            .w_full()
            .flex_shrink_0()
            .items_center()
            .rounded(CARD_RADIUS);
        if compact {
            card = card.w_full().h_full().p(px(4.0));
        } else {
            card = card
                .pt(CARD_PADDING_Y)
                .pb(CARD_PADDING_Y)
                .px(CARD_PADDING_X);
        }
        if hoverable {
            card = card
                .group_hover(preview_group.clone(), move |style| {
                    style.bg(hover_background)
                })
                .when(focus_within || actions_hovered, |card| {
                    card.bg(hover_background)
                });
        }

        // `.g-file-preview__image-container` / `__icon-container`.
        let mut preview_image = FilePreviewImage::new(format!("{id}-image"), file_type)
            .state(image_state)
            .compact(compact);
        if let Some(image) = image {
            preview_image = preview_image.source(image);
        }
        card = card.child(preview_image);

        if !compact {
            // `.g-file-preview__name`: `margin-block-start: 4px`, `width: 100%`,
            // `text-align: center`, secondary colour and ellipsis (`title` on the web).
            let name_text = file_name.clone();
            card = card.child(
                div()
                    .id(ElementId::Name(format!("{id}-name").into()))
                    // A definite width (the card content width) is what makes GPUI truncate the
                    // text with an ellipsis; `width: 100%` resolves to this same 100px in the
                    // web component.
                    .w(TEXT_WIDTH)
                    .mt(NAME_MARGIN_TOP)
                    .tooltip(move |window, cx| Tooltip::new(name_text.clone()).build(window, cx))
                    .child(
                        Text::new(file_name)
                            .color(TextColor::Secondary)
                            .ellipsis()
                            .align(TextAlign::Center),
                    ),
            );
            if let Some(description) = description.filter(|description| !description.is_empty()) {
                let description_text = description.clone();
                card = card.child(
                    div()
                        .id(ElementId::Name(format!("{id}-description").into()))
                        .w(TEXT_WIDTH)
                        .tooltip(move |window, cx| {
                            Tooltip::new(description_text.clone()).build(window, cx)
                        })
                        .child(
                            Text::new(description)
                                .color(TextColor::Secondary)
                                .ellipsis()
                                .align(TextAlign::Center),
                        ),
                );
            }
        }

        if selected {
            card = card.child(
                div()
                    .absolute()
                    .inset(px(-1.0))
                    .rounded(CARD_RADIUS + px(1.0))
                    .border_1()
                    .border_color(theme.color.line_brand),
            );
        }

        if let (Some(handler), Some(focus)) = (on_click, card_focus) {
            let bounds = Rc::new(Cell::new(Bounds::default()));
            let measure = bounds.clone();
            let pointer_handler = handler.clone();
            card = keyboard_focus_ring(
                card.track_focus(&focus).cursor_pointer(),
                &focus,
                theme.color.line_misc,
                px(0.0),
                window,
                cx,
            )
            .child(
                canvas(move |bounds, _, _| measure.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .on_click(move |event, window, cx| {
                if matches!(event, ClickEvent::Mouse(_)) {
                    pointer_handler(event, window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                if !focus.is_focused(window) || window.default_prevented() {
                    return;
                }
                let button = match event.keystroke.key.as_str() {
                    "enter" => KeyboardButton::Enter,
                    "space" => KeyboardButton::Space,
                    _ => return,
                };
                window.prevent_default();
                cx.stop_propagation();
                handler(
                    &ClickEvent::Keyboard(KeyboardClickEvent {
                        button,
                        bounds: bounds.get(),
                    }),
                    window,
                    cx,
                );
            });
        }

        let mut root = v_flex()
            .id(preview_id)
            .group(preview_group)
            .relative()
            .flex_shrink_0()
            .w(if compact {
                COMPACT_CARD_SIZE
            } else {
                CARD_WIDTH
            });
        if compact {
            root = root.h(COMPACT_CARD_SIZE);
        }
        root = root.child(card).children(mobile_actions);
        if let Some((mut panel, handles)) = desktop_actions {
            panel.visible |= card_focused;
            root = root.child(panel.panel(handles, window, cx));
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_types_match_gravity_order_and_names() {
        let names: Vec<&str> = FileType::ALL
            .iter()
            .map(|file_type| file_type.name())
            .collect();
        assert_eq!(
            names,
            vec![
                "default", "image", "video", "code", "archive", "music", "audio", "text", "pdf",
                "table"
            ]
        );
        assert_eq!(FileType::default(), FileType::Default);
    }

    #[test]
    fn mime_strings_are_resolved_like_get_file_type() {
        assert_eq!(FileType::from_type_name("image/png"), FileType::Image);
        assert_eq!(FileType::from_type_name("video/mp4"), FileType::Video);
        assert_eq!(FileType::from_type_name("audio/mpeg"), FileType::Audio);
        assert_eq!(FileType::from_type_name("text/plain"), FileType::Text);
        assert_eq!(FileType::from_type_name("application/pdf"), FileType::Pdf);
        assert_eq!(FileType::from_type_name("application/json"), FileType::Code);
        assert_eq!(
            FileType::from_type_name("application/vnd.ms-excel"),
            FileType::Table
        );
        assert_eq!(
            FileType::from_type_name("application/x-zip-compressed"),
            FileType::Archive
        );
        assert_eq!(FileType::from_type_name("music"), FileType::Music);
        assert_eq!(
            FileType::from_type_name("application/octet-stream"),
            FileType::Pdf
        );
        assert_eq!(FileType::from_type_name("nonsense"), FileType::Default);
        assert_eq!(FileType::from_type_name(""), FileType::Default);
    }

    #[test]
    fn file_name_extensions_are_detected() {
        assert_eq!(FileType::from_file_name("report.pdf"), FileType::Pdf);
        assert_eq!(FileType::from_file_name("photo.PNG"), FileType::Image);
        assert_eq!(FileType::from_file_name("clip.mp4"), FileType::Video);
        assert_eq!(FileType::from_file_name("song.mp3"), FileType::Audio);
        assert_eq!(FileType::from_file_name("bundle.zip"), FileType::Archive);
        assert_eq!(FileType::from_file_name("main.rs"), FileType::Code);
        assert_eq!(FileType::from_file_name("notes.md"), FileType::Text);
        assert_eq!(FileType::from_file_name("table.csv"), FileType::Table);
        assert_eq!(FileType::from_file_name("no-extension"), FileType::Default);
        assert_eq!(FileType::from_file_name("archive.tar"), FileType::Archive);
    }

    #[test]
    fn metrics_match_the_scss_variables() {
        assert_eq!(CARD_WIDTH, px(120.0));
        assert_eq!(COMPACT_CARD_SIZE, px(48.0));
        assert_eq!(CARD_RADIUS, px(8.0));
        assert_eq!(CARD_PADDING_Y, px(4.0));
        assert_eq!(CARD_PADDING_X, px(10.0));
        assert_eq!(IMAGE_WIDTH, px(96.0));
        assert_eq!(IMAGE_HEIGHT, px(64.0));
        assert_eq!(ICON_BOX, px(40.0));
        assert_eq!(ICON_RADIUS, px(4.0));
        assert_eq!(ButtonSize::S.height(), px(24.0));
        assert_eq!(ACTION_OFFSET, px(12.0));
    }

    #[test]
    fn icon_backgrounds_follow_the_scss_type_modifiers() {
        let theme = Theme::light();
        // image/video/code/archive/music share one colour; audio keeps the neutral one.
        assert_eq!(
            FileType::Image.icon_background(&theme),
            theme.color.base_misc_heavy.into()
        );
        assert_eq!(
            FileType::Music.icon_background(&theme),
            theme.color.base_misc_heavy.into()
        );
        assert_eq!(
            FileType::Audio.icon_background(&theme),
            theme.color.base_generic_medium.into()
        );
        assert_eq!(
            FileType::Text.icon_background(&theme),
            theme.color.base_info_heavy.into()
        );
        assert_eq!(
            FileType::Pdf.icon_background(&theme),
            theme.color.base_danger_medium.into()
        );
        assert_eq!(
            FileType::Table.icon_background(&theme),
            theme.color.base_positive_medium.into()
        );
        let dark = Theme::dark();
        for file_type in FileType::ALL {
            let _ = file_type.icon_background(&dark);
        }
    }
}
