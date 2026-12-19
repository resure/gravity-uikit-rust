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
//! * HTTP(S) and raster data URLs use the shared bounded image loader. HTTP requests use the
//!   GPUI application's configured client. Non-square sources retain the limits of GPUI's
//!   rounded cover images.
//! * Colour props take GPUI `Hsla` values instead of CSS colour strings; they come from the
//!   theme by default, so avatars follow light/dark mode automatically.
//! * The SCSS pseudo-elements `::before`/`::after` are painted as two absolutely positioned
//!   overlay divs (GPUI has no pseudo-elements).

use std::path::PathBuf;

use gpui::{
    AnyElement, App, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::components::raster_image::{RasterSource, RoundedCover};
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AvatarImage {
    /// An HTTP(S) or inline raster data URL (Gravity's `imgUrl`).
    Url(SharedString),
    /// A local file path (`.png`, `.jpg`, `.svg`, …).
    Path(PathBuf),
}

impl AvatarImage {
    fn source(&self) -> Option<RasterSource> {
        match self {
            Self::Url(url) => RasterSource::url(url),
            Self::Path(path) => Some(RasterSource::Path(path.clone())),
        }
    }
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
    accessible_image: Option<(gpui::ElementId, SharedString)>,
    content: Option<AvatarContent>,
    source_set: Vec<(f32, AvatarImage)>,
    image_fallback: Option<AvatarImage>,
    image_border: bool,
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
            accessible_image: None,
            content: None,
            source_set: Vec::new(),
            image_fallback: None,
            image_border: false,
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

    pub fn accessible_image(
        mut self,
        id: impl Into<gpui::ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        let label = label.into();
        self.accessible_image = (!label.is_empty()).then(|| (id.into(), label));
        self
    }

    /// An avatar showing the initials of `text` (Gravity's `text` prop).
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self::new().content(AvatarContent::Text(text.into()))
    }

    /// An avatar showing a Gravity icon (Gravity's `icon` prop).
    pub fn icon(icon: IconName) -> Self {
        Self::new().content(AvatarContent::Icon(icon))
    }

    /// An avatar whose `imgUrl` is an HTTP(S) or inline raster data URL.
    pub fn img_url(url: impl Into<SharedString>) -> Self {
        Self::new().content(AvatarContent::Image(AvatarImage::Url(url.into())))
    }

    /// An avatar rendered from a local image file.
    pub fn image_path(path: impl Into<PathBuf>) -> Self {
        Self::new().content(AvatarContent::Image(AvatarImage::Path(path.into())))
    }

    /// Supplies image candidates by device scale (Gravity's density-based `srcSet`).
    /// The smallest candidate at or above the display scale wins, with the primary image as 1x.
    pub fn source_set<I>(mut self, images: impl IntoIterator<Item = (f32, I)>) -> Self
    where
        I: Into<AvatarImage>,
    {
        self.source_set = images
            .into_iter()
            .filter(|(density, _)| density.is_finite() && *density > 0.0)
            .map(|(density, image)| (density, image.into()))
            .collect();
        self.source_set.sort_by(|a, b| a.0.total_cmp(&b.0));
        self
    }

    /// Uses another image if the primary image fails to load (Gravity's `fallbackImgUrl`).
    pub fn fallback_image(mut self, image: impl Into<AvatarImage>) -> Self {
        self.image_fallback = Some(image.into());
        self
    }

    /// Draws a 1px border around the image (Gravity's `withImageBorder`).
    pub fn with_image_border(mut self, border: bool) -> Self {
        self.image_border = border;
        self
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

    fn image_for_scale<'a>(&'a self, source: &'a AvatarImage, scale: f32) -> &'a AvatarImage {
        if let Some((density, image)) = self
            .source_set
            .iter()
            .find(|(density, _)| *density >= scale)
        {
            if scale <= 1.0 && *density > 1.0 {
                return source;
            }
            return image;
        }
        self.source_set
            .last()
            .filter(|(density, _)| *density >= 1.0)
            .map_or(source, |(_, image)| image)
    }

    fn render_content(&self, theme: &Theme, radius: Pixels, scale: f32) -> Option<AnyElement> {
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
            AvatarContent::Icon(name) => Icon::new(*name).size(size.icon_size()).into_any_element(),
            AvatarContent::Image(source) => {
                let size = size.icon_size();
                let fallback = avatar_bitmap(
                    self.image_fallback.as_ref().and_then(AvatarImage::source),
                    radius,
                    avatar_picture(size),
                );
                avatar_bitmap(
                    self.image_for_scale(source, scale).source(),
                    radius,
                    fallback,
                )
            }
        };
        Some(element)
    }
}

fn avatar_bitmap(source: Option<RasterSource>, radius: Pixels, fallback: AnyElement) -> AnyElement {
    match source {
        Some(source) => RoundedCover {
            source,
            radius,
            fallback,
        }
        .into_any_element(),
        None => fallback,
    }
}

fn avatar_picture(size: Pixels) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(IconName::Picture).size(size))
        .into_any_element()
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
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

        if let Some(content) = self.render_content(theme, radius, window.scale_factor()) {
            root = root.child(content);
        }

        if self.image_border && matches!(self.content, Some(AvatarContent::Image(_))) {
            root = root.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .border_1()
                    .border_color(theme.color.line_generic),
            );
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

        match self.accessible_image {
            Some((id, label)) => root
                .id(id)
                .role(gpui::Role::Image)
                .aria_label(label)
                .into_any_element(),
            None => root.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn avatar_names_survive_fallbacks_and_repeated_initials(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .child(
                        Avatar::text("Charles Darwin").accessible_image("first", "Charles Darwin"),
                    )
                    .child(Avatar::text("Chris Doe").accessible_image("second", "Chris Doe"))
                    .child(
                        Avatar::img_url("")
                            .fallback_image("invalid")
                            .accessible_image("portrait", "Isaac"),
                    )
                    .child(Avatar::icon(IconName::FaceRobot).accessible_image("robot", "Robot"))
                    .child(Avatar::text("Decorative"))
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert_eq!(tree.matches(r#""role": "Image""#).count(), 4, "{tree}");
        for label in ["Charles Darwin", "Chris Doe", "Isaac", "Robot"] {
            assert!(tree.contains(&format!(r#""label": "{label}""#)), "{tree}");
        }
    }

    #[test]
    fn display_text_matches_gravity() {
        assert_eq!(avatar_display_text("Charles Darwin", AvatarSize::M), "CD");
        assert_eq!(avatar_display_text("Charles Darwin", AvatarSize::X3s), "C");
        assert_eq!(avatar_display_text("Isaac", AvatarSize::S), "IS");
        assert_eq!(avatar_display_text("ui", AvatarSize::X2s), "UI");
        assert_eq!(avatar_display_text("Charles-Darwin", AvatarSize::L), "CD");
        assert_eq!(avatar_display_text("", AvatarSize::M), "");
    }

    #[test]
    fn image_sources_follow_display_density() {
        let primary = AvatarImage::from("primary");
        let avatar = Avatar::img_url("primary").source_set([
            (3.0, "high-density"),
            (f32::NAN, "invalid"),
            (2.0, "retina"),
            (0.5, "low-density"),
        ]);
        for (density, expected) in [
            (0.5, "low-density"),
            (1.0, "primary"),
            (1.5, "retina"),
            (2.0, "retina"),
            (2.5, "high-density"),
            (4.0, "high-density"),
        ] {
            assert_eq!(
                avatar.image_for_scale(&primary, density),
                &AvatarImage::from(expected)
            );
        }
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
        assert_eq!(outlined.background, Hsla::from(theme.color.base_background));
        let brand = Avatar::text("CD").theme(AvatarTheme::Brand).palette(&theme);
        assert_eq!(brand.background, Hsla::from(theme.color.base_brand));
    }
}
