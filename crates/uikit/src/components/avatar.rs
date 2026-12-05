//! Gravity [`Avatar`] — the compact identity badge for users, robots and other entities.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/Avatar/`: `Avatar.tsx`,
//! `Avatar.scss` (CSS block `.g-avatar`), `constants.ts` and the `AvatarText` / `AvatarIcon` /
//! `AvatarImage` sub-components, including the `getAvatarDisplayText` initials algorithm.
//! Covered: sizes `3xs`–`xl`, the `normal`/`brand` themes, the `filled`/`outlined` views, the
//! `circle`/`square` shapes, the background/border/text colour overrides and the
//! `--_--border-width` / `--_--inner-border-width` rings that make stacked avatars legible.
//!
//! Deviations from the web component:
//!
//! * No DOM attributes: `title`, `role`, `aria-*` and `data-qa` do not exist in GPUI.
//! * `imgUrl` is accepted for API parity, but remote/data URLs are not decoded — the crate
//!   deliberately has no image-loading dependency (only `gpui` + std). Such avatars render a
//!   neutral “picture” placeholder instead of a bitmap. A local image file *can* be shown with
//!   [`Avatar::image_path`], which uses GPUI's own image element (no extra dependency).
//! * Colour props take GPUI `Hsla` values instead of CSS colour strings; they come from the
//!   theme by default, so avatars follow light/dark mode automatically.
//! * The SCSS pseudo-elements `::before`/`::after` are painted as two absolutely positioned
//!   overlay divs (GPUI has no pseudo-elements).

use std::path::PathBuf;

use gpui::{
    AnyElement, App, Hsla, IntoElement, ObjectFit, Pixels, RenderOnce, SharedString, Styled,
    Window, div, img, prelude::*, px,
};

use crate::icons::{Icon, IconName};
use crate::theme::{ActiveTheme, TextMetrics, Theme};
use crate::typography::TextStyled;

/// The size of an avatar, mirroring Gravity's `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarSize {
    /// 16px (`3xs`).
    X3s,
    /// 20px (`2xs`).
    X2s,
    /// 24px (`xs`).
    Xs,
    /// 28px (`s`).
    S,
    /// 32px (`m`). The default.
    #[default]
    M,
    /// 42px (`l`).
    L,
    /// 50px (`xl`).
    Xl,
}

impl AvatarSize {
    /// Every size, in Gravity order.
    pub const ALL: [AvatarSize; 7] = [
        Self::X3s,
        Self::X2s,
        Self::Xs,
        Self::S,
        Self::M,
        Self::L,
        Self::Xl,
    ];

    /// The Gravity CSS name, e.g. `"3xs"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::X3s => "3xs",
            Self::X2s => "2xs",
            Self::Xs => "xs",
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The avatar side length in pixels (`$sizes` map of `Avatar/_variables.scss`).
    pub fn size(self) -> Pixels {
        match self {
            Self::X3s => px(16.0),
            Self::X2s => px(20.0),
            Self::Xs => px(24.0),
            Self::S => px(28.0),
            Self::M => px(32.0),
            Self::L => px(42.0),
            Self::Xl => px(50.0),
        }
    }

    /// The typography of the initials (`--_--font-*` in `Avatar.scss`): the caption scale up to
    /// `s`, the subheader scale for `m`–`xl`.
    pub fn text_metrics(self, theme: &Theme) -> TextMetrics {
        let typography = &theme.typography;
        match self {
            Self::X3s | Self::X2s | Self::Xs => typography.caption_1,
            Self::S => typography.caption_2,
            Self::M | Self::L => typography.subheader_1,
            Self::Xl => typography.subheader_2,
        }
    }

    /// The icon size (`avatarSizeToIconSize` of `AvatarIcon.tsx`).
    pub fn icon_size(self) -> Pixels {
        match self {
            Self::X3s => px(10.0),
            Self::X2s => px(12.0),
            Self::Xs => px(14.0),
            Self::S | Self::M => px(16.0),
            Self::L => px(20.0),
            Self::Xl => px(24.0),
        }
    }

    /// Corner radius of a `square` avatar (`--_--border-radius` of `shape_square`).
    pub fn square_radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::X3s | Self::X2s | Self::Xs => theme.radius.xs,
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }

    /// The outer ring width of a bordered/outlined avatar (`--_--border-width`).
    pub fn border_width(self) -> Pixels {
        match self {
            Self::X3s | Self::X2s => px(1.5),
            Self::Xs | Self::S | Self::M | Self::L | Self::Xl => px(2.0),
        }
    }

    /// The inner (background-coloured) ring width (`--_--inner-border-width`).
    pub fn inner_border_width(self) -> Pixels {
        match self {
            Self::X3s | Self::X2s => px(2.5),
            Self::Xs | Self::S | Self::M | Self::L | Self::Xl => px(3.0),
        }
    }
}

/// The colour theme of an avatar, mirroring Gravity's `theme` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarTheme {
    /// Grey “misc” colours. The default.
    #[default]
    Normal,
    /// Brand (yellow) colours.
    Brand,
}

impl AvatarTheme {
    /// The Gravity CSS name, `"normal"` or `"brand"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Brand => "brand",
        }
    }
}

/// The background treatment of an avatar, mirroring Gravity's `view` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarView {
    /// A filled background with themed content. The default.
    #[default]
    Filled,
    /// The page background plus a themed border ring.
    Outlined,
}

impl AvatarView {
    /// The Gravity CSS name, `"filled"` or `"outlined"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Filled => "filled",
            Self::Outlined => "outlined",
        }
    }
}

/// The shape of an avatar, mirroring Gravity's `shape` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarShape {
    /// A full circle. The default.
    #[default]
    Circle,
    /// A rounded square whose radius follows the size (`shape_square`).
    Square,
}

impl AvatarShape {
    /// The Gravity CSS name, `"circle"` or `"square"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Square => "square",
        }
    }
}

/// The image source of an [`AvatarContent::Image`] avatar.
///
/// The web component always takes an `imgUrl`. GPUI cannot decode a URL or a `data:` URI without
/// pulling in an image-loading stack, so the two cases are spelled out instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AvatarImage {
    /// A remote (`http(s)://`) or `data:` URL, kept for API parity with Gravity's `imgUrl`.
    ///
    /// It is **not** decoded: the avatar shows the neutral picture placeholder. This is a
    /// deliberate deviation (see the module docs).
    Url(SharedString),
    /// A local file path (`.png`, `.jpg`, `.svg`, …), rendered by GPUI's built-in `img` element.
    Path(PathBuf),
}

impl From<&str> for AvatarImage {
    fn from(url: &str) -> Self {
        Self::Url(url.to_string().into())
    }
}

impl From<String> for AvatarImage {
    fn from(url: String) -> Self {
        Self::Url(url.into())
    }
}

impl From<SharedString> for AvatarImage {
    fn from(url: SharedString) -> Self {
        Self::Url(url)
    }
}

impl From<PathBuf> for AvatarImage {
    fn from(path: PathBuf) -> Self {
        Self::Path(path)
    }
}

/// The content of an avatar: initials, an icon or an image, mirroring the three Gravity
/// sub-components `AvatarText`, `AvatarIcon` and `AvatarImage`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AvatarContent {
    /// Initials derived from a name via [`avatar_display_text`] (Gravity `AvatarText`).
    Text(SharedString),
    /// A Gravity icon (Gravity `AvatarIcon`).
    Icon(IconName),
    /// An image (Gravity `AvatarImage`).
    Image(AvatarImage),
}

impl From<&str> for AvatarContent {
    fn from(text: &str) -> Self {
        Self::Text(text.to_string().into())
    }
}

impl From<String> for AvatarContent {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

impl From<SharedString> for AvatarContent {
    fn from(text: SharedString) -> Self {
        Self::Text(text)
    }
}

impl From<IconName> for AvatarContent {
    fn from(icon: IconName) -> Self {
        Self::Icon(icon)
    }
}

impl From<AvatarImage> for AvatarContent {
    fn from(image: AvatarImage) -> Self {
        Self::Image(image)
    }
}

/// The display initials Gravity shows for a text avatar (`getAvatarDisplayText` in
/// `AvatarText/utils.ts`).
///
/// * `3xs` keeps a single letter;
/// * multi-word names use the first letter of the first two words, uppercased;
/// * single words use their first two characters, uppercased.
/// Words are separated by any non-letter character, exactly like Gravity's
/// `/[^\p{L}]+/u` split.
pub fn avatar_display_text(text: &str, size: AvatarSize) -> SharedString {
    let mut text_chars = text.chars();
    if size == AvatarSize::X3s {
        return text_chars
            .next()
            .map(|first| first.to_uppercase().collect::<String>())
            .unwrap_or_default()
            .into();
    }

    let words: Vec<&str> = text
        .split(|character: char| !character.is_alphabetic())
        .filter(|word| !word.is_empty())
        .collect();

    let display = if words.len() <= 1 {
        text.chars().take(2).collect::<String>()
    } else {
        let mut display = String::new();
        for word in words.iter().take(2) {
            if let Some(first) = word.chars().next() {
                display.push(first);
            }
        }
        display
    };

    display.to_uppercase().into()
}

/// A user or entity avatar.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Avatar, AvatarSize};
/// # fn build() -> impl gpui::IntoElement {
/// Avatar::text("Charles Darwin").size(AvatarSize::L)
/// # }
/// ```
#[derive(Clone, Debug, IntoElement)]
pub struct Avatar {
    content: Option<AvatarContent>,
    size: AvatarSize,
    theme: AvatarTheme,
    view: AvatarView,
    shape: AvatarShape,
    background_color: Option<Hsla>,
    border_color: Option<Hsla>,
    text_color: Option<Hsla>,
    border_width: Option<Pixels>,
    inner_border_width: Option<Pixels>,
}

impl Avatar {
    /// An empty avatar with the default `m` size, `normal` theme, `filled` view and `circle`
    /// shape (Gravity renders an empty `m` avatar when no content prop is passed).
    pub fn new() -> Self {
        Self {
            content: None,
            size: AvatarSize::M,
            theme: AvatarTheme::Normal,
            view: AvatarView::Filled,
            shape: AvatarShape::Circle,
            background_color: None,
            border_color: None,
            text_color: None,
            border_width: None,
            inner_border_width: None,
        }
    }

    /// An avatar showing the initials of `text` (Gravity's `text` prop).
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self::new().content(AvatarContent::Text(text.into()))
    }

    /// An avatar showing a Gravity icon (Gravity's `icon` prop).
    pub fn icon(icon: IconName) -> Self {
        Self::new().content(AvatarContent::Icon(icon))
    }

    /// An avatar whose `imgUrl` is a remote or `data:` URL.
    ///
    /// The URL is kept for API parity only — it is not loaded (see [`AvatarImage::Url`]);
    /// the avatar renders the picture placeholder instead.
    pub fn img_url(url: impl Into<SharedString>) -> Self {
        Self::new().content(AvatarContent::Image(AvatarImage::Url(url.into())))
    }

    /// An avatar rendered from a local image file via GPUI's `img` element.
    pub fn image_path(path: impl Into<PathBuf>) -> Self {
        Self::new().content(AvatarContent::Image(AvatarImage::Path(path.into())))
    }

    /// Sets the content of the avatar.
    pub fn content(mut self, content: impl Into<AvatarContent>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// The size of the avatar.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// The colour theme (`normal` or `brand`).
    pub fn theme(mut self, theme: AvatarTheme) -> Self {
        self.theme = theme;
        self
    }

    /// The background treatment (`filled` or `outlined`).
    pub fn view(mut self, view: AvatarView) -> Self {
        self.view = view;
        self
    }

    /// The shape (`circle` or `square`).
    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    /// Overrides the background colour (Gravity's `backgroundColor` prop).
    pub fn background_color(mut self, color: impl Into<Hsla>) -> Self {
        self.background_color = Some(color.into());
        self
    }

    /// Overrides the content colour (Gravity's `color` prop for text/icon avatars).
    pub fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.text_color = Some(color.into());
        self
    }

    /// Draws the ring in `color` (Gravity's `borderColor` prop, which enables `with-border`).
    pub fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.border_color = Some(color.into());
        self
    }

    /// Overrides the outer ring width (`--g-avatar-border-width`).
    pub fn border_width(mut self, width: impl Into<Pixels>) -> Self {
        self.border_width = Some(width.into());
        self
    }

    /// Overrides the inner, background-coloured ring width (`--g-avatar-inner-border-width`).
    pub fn inner_border_width(mut self, width: impl Into<Pixels>) -> Self {
        self.inner_border_width = Some(width.into());
        self
    }

    /// The size of this avatar.
    pub fn avatar_size(&self) -> AvatarSize {
        self.size
    }

    /// The content of this avatar.
    pub fn avatar_content(&self) -> Option<&AvatarContent> {
        self.content.as_ref()
    }

    /// Returns a copy of this avatar with its size forced to `size` (used by [`super::user::User`]
    /// and [`super::user_label::UserLabel`], which drive the avatar size).
    pub(crate) fn with_size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Resolves the (background, content, ring) colours of the theme/view combination.
    fn palette(&self, theme: &Theme) -> AvatarPalette {
        let colors = &theme.color;
        match (self.theme, self.view) {
            (AvatarTheme::Normal, AvatarView::Filled) => AvatarPalette {
                background: colors.base_misc_light.into(),
                text: colors.text_misc.into(),
                border: colors.text_misc.into(),
            },
            (AvatarTheme::Normal, AvatarView::Outlined) => AvatarPalette {
                background: colors.base_background.into(),
                text: colors.text_misc.into(),
                border: colors.text_misc.into(),
            },
            (AvatarTheme::Brand, AvatarView::Filled) => AvatarPalette {
                background: colors.base_brand.into(),
                text: colors.text_brand_contrast.into(),
                border: colors.text_brand_contrast.into(),
            },
            (AvatarTheme::Brand, AvatarView::Outlined) => AvatarPalette {
                background: colors.base_background.into(),
                text: colors.text_brand.into(),
                border: colors.text_brand.into(),
            },
        }
    }

    fn render_content(&self, theme: &Theme) -> Option<AnyElement> {
        let size = self.size;
        let content = self.content.as_ref()?;
        let element: AnyElement = match content {
            AvatarContent::Text(text) => div()
                .flex()
                .items_center()
                .justify_center()
                .text_metrics(size.text_metrics(theme), theme)
                .child(avatar_display_text(text, size))
                .into_any_element(),
            AvatarContent::Icon(name) => Icon::new(*name)
                .size(size.icon_size())
                .into_any_element(),
            AvatarContent::Image(AvatarImage::Path(path)) => img(path.clone())
                .object_fit(ObjectFit::Cover)
                .w_full()
                .h_full()
                .into_any_element(),
            // No image loader for remote/data URLs: show the neutral picture placeholder.
            AvatarContent::Image(AvatarImage::Url(_)) => div()
                .flex()
                .items_center()
                .justify_center()
                .w_full()
                .h_full()
                .child(Icon::new(IconName::Picture).size(size.icon_size()))
                .into_any_element(),
        };
        Some(element)
    }
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new()
    }
}

/// The three colours resolved from a `(theme, view)` pair.
struct AvatarPalette {
    background: Hsla,
    text: Hsla,
    border: Hsla,
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let size = self.size;
        let side = size.size();
        let radius = match self.shape {
            AvatarShape::Circle => px(100.0),
            AvatarShape::Square => size.square_radius(theme),
        };

        let palette = self.palette(theme);
        let background = self.background_color.unwrap_or(palette.background);
        let text_color = self.text_color.unwrap_or(palette.text);
        let border_color = self.border_color.unwrap_or(palette.border);
        let border_width = self.border_width.unwrap_or_else(|| size.border_width());
        let inner_border_width = self
            .inner_border_width
            .unwrap_or_else(|| size.inner_border_width());
        // `Avatar.scss`: the rings appear for `_with-border` (an explicit `borderColor`) and for
        // the `_view_outlined` view.
        let with_border = self.view == AvatarView::Outlined || self.border_color.is_some();

        let mut root = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .overflow_hidden()
            .w(side)
            .h(side)
            .rounded(radius)
            .bg(background)
            .text_color(text_color);

        if let Some(content) = self.render_content(theme) {
            root = root.child(content);
        }

        if with_border {
            // `::before` — the background-coloured inner ring that separates stacked avatars.
            root = root.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .border(inner_border_width)
                    .border_color(theme.color.base_background),
            );
            // `::after` — the visible outer ring (`--g-avatar-border-color`).
            root = root.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .border(border_width)
                    .border_color(border_color),
            );
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_text_matches_gravity() {
        assert_eq!(
            avatar_display_text("Charles Darwin", AvatarSize::M),
            "CD"
        );
        assert_eq!(avatar_display_text("Charles Darwin", AvatarSize::X3s), "C");
        assert_eq!(avatar_display_text("Isaac", AvatarSize::S), "IS");
        assert_eq!(avatar_display_text("ui", AvatarSize::X2s), "UI");
        assert_eq!(avatar_display_text("Charles-Darwin", AvatarSize::L), "CD");
        assert_eq!(avatar_display_text("", AvatarSize::M), "");
    }

    #[test]
    fn sizes_match_the_scss_variables() {
        let expected = [16.0, 20.0, 24.0, 28.0, 32.0, 42.0, 50.0];
        for (size, expected) in AvatarSize::ALL.into_iter().zip(expected) {
            assert_eq!(size.size(), px(expected), "size {}", size.name());
        }
    }

    #[test]
    fn square_radii_follow_the_size_scale() {
        let theme = Theme::light();
        assert_eq!(AvatarSize::X3s.square_radius(&theme), theme.radius.xs);
        assert_eq!(AvatarSize::Xs.square_radius(&theme), theme.radius.xs);
        assert_eq!(AvatarSize::S.square_radius(&theme), theme.radius.s);
        assert_eq!(AvatarSize::M.square_radius(&theme), theme.radius.m);
        assert_eq!(AvatarSize::L.square_radius(&theme), theme.radius.l);
        assert_eq!(AvatarSize::Xl.square_radius(&theme), theme.radius.xl);
    }

    #[test]
    fn palette_uses_theme_tokens() {
        let theme = Theme::light();
        let filled = Avatar::text("CD").palette(&theme);
        assert_eq!(filled.background, Hsla::from(theme.color.base_misc_light));
        let outlined = Avatar::text("CD")
            .view(AvatarView::Outlined)
            .palette(&theme);
        assert_eq!(
            outlined.background,
            Hsla::from(theme.color.base_background)
        );
        let brand = Avatar::text("CD").theme(AvatarTheme::Brand).palette(&theme);
        assert_eq!(brand.background, Hsla::from(theme.color.base_brand));
    }
}
