//! Gravity typography: the [`Text`] element and helpers to apply text styles to any element.

use gpui::{
    App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, TextAlign,
    Window, div,
};

use crate::theme::{ActiveTheme, FontFamily, TextMetrics, Theme};

/// A variant of the Gravity typography scale (`--g-text-*` tokens).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextVariant {
    Display4,
    Display3,
    Display2,
    Display1,
    Header2,
    Header1,
    Subheader3,
    Subheader2,
    Subheader1,
    Body3,
    Body2,
    /// The default text style.
    #[default]
    Body1,
    BodyShort,
    Caption2,
    Caption1,
    Code3,
    CodeInline3,
    Code2,
    CodeInline2,
    Code1,
    CodeInline1,
}

impl TextVariant {
    /// The Gravity CSS name, e.g. `"body-1"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Display4 => "display-4",
            Self::Display3 => "display-3",
            Self::Display2 => "display-2",
            Self::Display1 => "display-1",
            Self::Header2 => "header-2",
            Self::Header1 => "header-1",
            Self::Subheader3 => "subheader-3",
            Self::Subheader2 => "subheader-2",
            Self::Subheader1 => "subheader-1",
            Self::Body3 => "body-3",
            Self::Body2 => "body-2",
            Self::Body1 => "body-1",
            Self::BodyShort => "body-short",
            Self::Caption2 => "caption-2",
            Self::Caption1 => "caption-1",
            Self::Code3 => "code-3",
            Self::CodeInline3 => "code-inline-3",
            Self::Code2 => "code-2",
            Self::CodeInline2 => "code-inline-2",
            Self::Code1 => "code-1",
            Self::CodeInline1 => "code-inline-1",
        }
    }

    /// The metrics of this variant in the active theme.
    pub fn metrics(self, theme: &Theme) -> TextMetrics {
        let typography = &theme.typography;
        match self {
            Self::Display4 => typography.display_4,
            Self::Display3 => typography.display_3,
            Self::Display2 => typography.display_2,
            Self::Display1 => typography.display_1,
            Self::Header2 => typography.header_2,
            Self::Header1 => typography.header_1,
            Self::Subheader3 => typography.subheader_3,
            Self::Subheader2 => typography.subheader_2,
            Self::Subheader1 => typography.subheader_1,
            Self::Body3 => typography.body_3,
            Self::Body2 => typography.body_2,
            Self::Body1 => typography.body_1,
            Self::BodyShort => typography.body_short,
            Self::Caption2 => typography.caption_2,
            Self::Caption1 => typography.caption_1,
            Self::Code3 => typography.code_3,
            Self::CodeInline3 => typography.code_inline_3,
            Self::Code2 => typography.code_2,
            Self::CodeInline2 => typography.code_inline_2,
            Self::Code1 => typography.code_1,
            Self::CodeInline1 => typography.code_inline_1,
        }
    }
}

/// A Gravity text colour (`--g-color-text-*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextColor {
    Primary,
    Complementary,
    Secondary,
    Hint,
    Info,
    InfoHeavy,
    Positive,
    PositiveHeavy,
    Warning,
    WarningHeavy,
    Danger,
    DangerHeavy,
    Utility,
    UtilityHeavy,
    Misc,
    MiscHeavy,
    Brand,
    BrandHeavy,
    Link,
    LinkHover,
    LinkVisited,
    LinkVisitedHover,
    DarkPrimary,
    DarkComplementary,
    DarkSecondary,
    LightPrimary,
    LightComplementary,
    LightSecondary,
    LightHint,
    InvertedPrimary,
    InvertedComplementary,
    InvertedSecondary,
    InvertedHint,
}

impl TextColor {
    /// The Gravity CSS name, e.g. `"secondary"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Complementary => "complementary",
            Self::Secondary => "secondary",
            Self::Hint => "hint",
            Self::Info => "info",
            Self::InfoHeavy => "info-heavy",
            Self::Positive => "positive",
            Self::PositiveHeavy => "positive-heavy",
            Self::Warning => "warning",
            Self::WarningHeavy => "warning-heavy",
            Self::Danger => "danger",
            Self::DangerHeavy => "danger-heavy",
            Self::Utility => "utility",
            Self::UtilityHeavy => "utility-heavy",
            Self::Misc => "misc",
            Self::MiscHeavy => "misc-heavy",
            Self::Brand => "brand",
            Self::BrandHeavy => "brand-heavy",
            Self::Link => "link",
            Self::LinkHover => "link-hover",
            Self::LinkVisited => "link-visited",
            Self::LinkVisitedHover => "link-visited-hover",
            Self::DarkPrimary => "dark-primary",
            Self::DarkComplementary => "dark-complementary",
            Self::DarkSecondary => "dark-secondary",
            Self::LightPrimary => "light-primary",
            Self::LightComplementary => "light-complementary",
            Self::LightSecondary => "light-secondary",
            Self::LightHint => "light-hint",
            Self::InvertedPrimary => "inverted-primary",
            Self::InvertedComplementary => "inverted-complementary",
            Self::InvertedSecondary => "inverted-secondary",
            Self::InvertedHint => "inverted-hint",
        }
    }

    /// The colour value in the active theme.
    pub fn color(self, theme: &Theme) -> Hsla {
        let c = &theme.color;
        let rgba = match self {
            Self::Primary => c.text_primary,
            Self::Complementary => c.text_complementary,
            Self::Secondary => c.text_secondary,
            Self::Hint => c.text_hint,
            Self::Info => c.text_info,
            Self::InfoHeavy => c.text_info_heavy,
            Self::Positive => c.text_positive,
            Self::PositiveHeavy => c.text_positive_heavy,
            Self::Warning => c.text_warning,
            Self::WarningHeavy => c.text_warning_heavy,
            Self::Danger => c.text_danger,
            Self::DangerHeavy => c.text_danger_heavy,
            Self::Utility => c.text_utility,
            Self::UtilityHeavy => c.text_utility_heavy,
            Self::Misc => c.text_misc,
            Self::MiscHeavy => c.text_misc_heavy,
            Self::Brand => c.text_brand,
            Self::BrandHeavy => c.text_brand_heavy,
            Self::Link => c.text_link,
            Self::LinkHover => c.text_link_hover,
            Self::LinkVisited => c.text_link_visited,
            Self::LinkVisitedHover => c.text_link_visited_hover,
            Self::DarkPrimary => c.text_dark_primary,
            Self::DarkComplementary => c.text_dark_complementary,
            Self::DarkSecondary => c.text_dark_secondary,
            Self::LightPrimary => c.text_light_primary,
            Self::LightComplementary => c.text_light_complementary,
            Self::LightSecondary => c.text_light_secondary,
            Self::LightHint => c.text_light_hint,
            Self::InvertedPrimary => c.text_inverted_primary,
            Self::InvertedComplementary => c.text_inverted_complementary,
            Self::InvertedSecondary => c.text_inverted_secondary,
            Self::InvertedHint => c.text_inverted_hint,
        };
        rgba.into()
    }
}

/// Extension trait that applies Gravity text metrics to any styled element.
pub trait TextStyled: Sized {
    /// Applies the font family, size, line height and weight of `metrics`.
    fn text_metrics(self, metrics: TextMetrics, theme: &Theme) -> Self;

    /// Applies a typography variant.
    fn text_variant(self, variant: TextVariant, theme: &Theme) -> Self;

    /// Applies the font family of the theme (`Inter` for sans text).
    fn font_sans(self, theme: &Theme) -> Self;

    /// Applies the theme's monospace font family.
    fn font_mono(self, theme: &Theme) -> Self;
}

impl<T: Styled> TextStyled for T {
    fn text_metrics(self, metrics: TextMetrics, theme: &Theme) -> Self {
        let family = match metrics.font_family {
            FontFamily::Sans => theme.font_sans,
            FontFamily::Mono => theme.font_mono,
        };
        self.font_family(family)
            .text_size(metrics.font_size)
            .line_height(metrics.line_height)
            .font_weight(metrics.font_weight)
    }

    fn text_variant(self, variant: TextVariant, theme: &Theme) -> Self {
        self.text_metrics(variant.metrics(theme), theme)
    }

    fn font_sans(self, theme: &Theme) -> Self {
        self.font_family(theme.font_sans)
    }

    fn font_mono(self, theme: &Theme) -> Self {
        self.font_family(theme.font_mono)
    }
}

/// A paragraph of text styled with the Gravity typography scale.
///
/// This is the Rust equivalent of Gravity's `<Text>` component. It renders a single (possibly
/// multi-line) run of text. For rich inline content, compose several `Text` elements inside a
/// flex container.
#[derive(Clone, Debug, PartialEq, IntoElement)]
pub struct Text {
    content: SharedString,
    variant: TextVariant,
    color: Option<TextColor>,
    weight: Option<FontWeight>,
    italic: bool,
    underline: bool,
    strikethrough: bool,
    ellipsis: bool,
    line_clamp: Option<usize>,
    align: Option<TextAlign>,
    nowrap: bool,
}

impl Text {
    /// Text with the default `body-1` variant and the `primary` colour.
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self {
            content: content.into(),
            variant: TextVariant::Body1,
            color: None,
            weight: None,
            italic: false,
            underline: false,
            strikethrough: false,
            ellipsis: false,
            line_clamp: None,
            align: None,
            nowrap: false,
        }
    }

    /// A heading shortcut (`header-2`, the largest heading).
    pub fn heading(content: impl Into<SharedString>) -> Self {
        Self::new(content).variant(TextVariant::Header2)
    }

    /// A sub-heading shortcut (`subheader-2`).
    pub fn subheading(content: impl Into<SharedString>) -> Self {
        Self::new(content).variant(TextVariant::Subheader2)
    }

    pub fn variant(mut self, variant: TextVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn color(mut self, color: TextColor) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides the font weight of the variant (Gravity's accent weight is
    /// [`FontWeight::SEMIBOLD`]).
    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }

    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    pub fn strikethrough(mut self) -> Self {
        self.strikethrough = true;
        self
    }

    /// Truncate with an ellipsis when the text does not fit on one line.
    pub fn ellipsis(mut self) -> Self {
        self.ellipsis = true;
        self
    }

    /// Clamp the text to `lines` lines, ending the visible part with an ellipsis.
    pub fn line_clamp(mut self, lines: usize) -> Self {
        self.line_clamp = Some(lines);
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = Some(align);
        self
    }

    pub fn nowrap(mut self) -> Self {
        self.nowrap = true;
        self
    }

    /// The text content.
    pub fn content(&self) -> &SharedString {
        &self.content
    }
}

impl RenderOnce for Text {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let metrics = self.variant.metrics(theme);
        let mut text = div()
            .text_metrics(metrics, theme)
            .text_color(
                self.color
                    .unwrap_or(TextColor::Primary)
                    .color(theme),
            );

        if let Some(weight) = self.weight {
            text = text.font_weight(weight);
        }
        if self.italic {
            text = text.italic();
        }
        if self.underline {
            text = text.underline();
        }
        if self.strikethrough {
            text = text.line_through();
        }
        if let Some(align) = self.align {
            text = text.text_align(align);
        }
        if self.ellipsis {
            text = text
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .max_w_full();
        } else if let Some(lines) = self.line_clamp {
            text = text.overflow_hidden().line_clamp(lines);
        } else if self.nowrap {
            text = text.whitespace_nowrap();
        }

        text.child(self.content)
    }
}

/// Convenience constructors mirroring the most common Gravity text styles.
impl From<&str> for Text {
    fn from(content: &str) -> Self {
        Self::new(content.to_string())
    }
}

impl From<String> for Text {
    fn from(content: String) -> Self {
        Self::new(content)
    }
}

impl From<SharedString> for Text {
    fn from(content: SharedString) -> Self {
        Self::new(content)
    }
}

/// Apply a text colour to any input element (`TextInput` etc.) via a `TextColor`.
pub fn text_color_value(theme: &Theme, color: TextColor) -> Hsla {
    color.color(theme)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    #[test]
    fn all_variants_exist_in_the_typography_scale() {
        let theme = Theme::light();
        let mut known: Vec<&str> = theme.typography.all().iter().map(|(name, _)| *name).collect();
        known.sort();
        for variant in [
            TextVariant::Display1,
            TextVariant::Display2,
            TextVariant::Display3,
            TextVariant::Display4,
            TextVariant::Header1,
            TextVariant::Header2,
            TextVariant::Subheader1,
            TextVariant::Subheader2,
            TextVariant::Subheader3,
            TextVariant::Body1,
            TextVariant::Body2,
            TextVariant::Body3,
            TextVariant::BodyShort,
            TextVariant::Caption1,
            TextVariant::Caption2,
            TextVariant::Code1,
            TextVariant::Code2,
            TextVariant::Code3,
            TextVariant::CodeInline1,
            TextVariant::CodeInline2,
            TextVariant::CodeInline3,
        ] {
            assert!(
                known.contains(&variant.name()),
                "{} missing from generated tokens",
                variant.name()
            );
        }
    }

    #[test]
    fn text_colors_resolve() {
        let theme = Theme::light();
        for color in [
            TextColor::Primary,
            TextColor::Secondary,
            TextColor::Hint,
            TextColor::Danger,
            TextColor::Brand,
        ] {
            let _ = color.color(&theme);
        }
    }
}
