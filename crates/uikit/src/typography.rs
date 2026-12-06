//! Gravity typography: the [`Text`] element and helpers to apply text styles to any element.
//! Text overflow follows `Text/text/text.scss` in Gravity UI UIKit v8.3.0.

use std::{cell::RefCell, collections::HashMap, ops::Range, rc::Rc};

use gpui::{
    App, AvailableSpace, Bounds, ContentMask, Element, ElementId, FontWeight, GlobalElementId,
    Hsla, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, RenderOnce, ShapedLine,
    SharedString, Size, Styled, StyledText, TextAlign, TextStyle, Window, WrappedLine, div, point,
    prelude::FluentBuilder, size,
};
use unicode_bidi::{BidiClass, BidiInfo, Level, bidi_class};

use crate::selectable_text::{
    Geometry, LinkHover, SelectableText, SelectionPaint, selection_enabled,
};
use crate::theme::{ActiveTheme, FontFamily, TextMetrics, Theme, direction};

mod wrapping;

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

    /// The group in Gravity's `--g-text-*-font-family` token.
    pub fn font_group(self) -> &'static str {
        self.name().split_once('-').unwrap().0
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
        self.font_family(theme.font_family(metrics.font_family))
            .text_size(metrics.font_size)
            .line_height(metrics.line_height)
            .font_weight(metrics.font_weight)
    }

    fn text_variant(self, variant: TextVariant, theme: &Theme) -> Self {
        self.text_metrics(variant.metrics(theme), theme)
            .font_family(theme.text_font_family(variant))
    }

    fn font_sans(self, theme: &Theme) -> Self {
        self.font_family(theme.font_family(FontFamily::Sans))
    }

    fn font_mono(self, theme: &Theme) -> Self {
        self.font_family(theme.font_family(FontFamily::Mono))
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
    variant: Option<TextVariant>,
    color: Option<TextColor>,
    weight: Option<FontWeight>,
    italic: bool,
    underline: bool,
    strikethrough: bool,
    ellipsis: bool,
    line_clamp: Option<usize>,
    align: Option<TextAlign>,
    white_space: Option<TextWhiteSpace>,
    word_break: Option<TextWordBreak>,
    selectable: bool,
}

/// The whitespace behavior of a Gravity Text element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextWhiteSpace {
    /// Use Gravity's normal whitespace handling.
    #[default]
    Normal,
    /// Collapse whitespace and keep the content on one line.
    Nowrap,
    /// Preserve consecutive spaces and line breaks and allow wrapping after a space.
    BreakSpaces,
}

/// The boundaries at which a Gravity Text element can wrap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextWordBreak {
    #[default]
    Normal,
    /// Break within a word when needed to fill the line.
    BreakAll,
    /// Prefer word boundaries and allow emergency breaks, including beside nonbreaking spaces.
    BreakWord,
}

impl Text {
    /// Text with the default `body-1` variant and the `primary` colour.
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self {
            content: content.into(),
            variant: Some(TextVariant::Body1),
            color: Some(TextColor::Primary),
            weight: None,
            italic: false,
            underline: false,
            strikethrough: false,
            ellipsis: false,
            line_clamp: None,
            align: None,
            white_space: None,
            word_break: None,
            selectable: true,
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
        self.variant = Some(variant);
        self
    }

    /// Uses the parent text metrics, like Gravity's `variant="inherit"`.
    pub fn inherit_typography(mut self) -> Self {
        self.variant = None;
        self
    }

    pub fn color(mut self, color: TextColor) -> Self {
        self.color = Some(color);
        self
    }

    /// Uses the parent text color, like Gravity's `color="inherit"`.
    pub fn inherit_color(mut self) -> Self {
        self.color = None;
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

    /// Truncate lines that overflow horizontally with an ellipsis.
    pub fn ellipsis(mut self) -> Self {
        self.ellipsis = true;
        self
    }

    /// Clamp overflowing text to `lines` lines with a final ellipsis. Zero uses Gravity's two-line default.
    pub fn line_clamp(mut self, lines: usize) -> Self {
        self.line_clamp = Some(if lines == 0 { 2 } else { lines });
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = Some(align);
        self
    }

    pub fn nowrap(self) -> Self {
        self.white_space(TextWhiteSpace::Nowrap)
    }

    pub fn white_space(mut self, white_space: TextWhiteSpace) -> Self {
        self.white_space = Some(white_space);
        self
    }

    pub fn word_break(mut self, word_break: TextWordBreak) -> Self {
        self.word_break = Some(word_break);
        self
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// The text content.
    pub fn content(&self) -> &SharedString {
        &self.content
    }
}

impl RenderOnce for Text {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut text = div()
            .when_some(self.variant, |text, variant| {
                text.text_variant(variant, theme)
            })
            .when_some(self.color, |text, color| {
                text.text_color(color.color(theme))
            });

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
        let preserve_spaces = self.white_space == Some(TextWhiteSpace::BreakSpaces);
        let rtl = direction(cx).is_rtl();
        let align = self.align.or_else(|| {
            (preserve_spaces
                && self.ellipsis
                && rtl
                && window.text_style().text_align == TextAlign::Left)
                .then_some(TextAlign::Right)
        });
        if let Some(align) = align {
            text = text.text_align(align);
        }
        let nowrap = self.white_space == Some(TextWhiteSpace::Nowrap);
        let wrap = self.white_space.is_some() || self.word_break.is_some();
        let selection = if self.selectable && selection_enabled(cx) {
            Selection::Anonymous
        } else {
            Selection::Off
        };
        if self.ellipsis && (nowrap || !preserve_spaces && self.line_clamp.is_none()) {
            text.overflow_hidden()
                .min_w_0()
                .max_w_full()
                .child(OverflowText(
                    collapse_html_whitespace(self.content),
                    TextOverflowMode::SingleLine { ellipsis: true },
                    selection,
                ))
        } else if nowrap {
            if self.line_clamp.is_some() {
                text = text.overflow_hidden().min_w_0().max_w_full();
            }
            let text = text.whitespace_nowrap();
            let content = collapse_html_whitespace(self.content);
            if rtl {
                text.child(OverflowText(
                    content,
                    TextOverflowMode::SingleLine { ellipsis: false },
                    selection,
                ))
            } else if matches!(selection, Selection::Off) {
                text.child(content)
            } else {
                text.child(SelectableText::new(None, content))
            }
        } else if wrap {
            if self.line_clamp.is_some() || self.ellipsis {
                text = text.overflow_hidden().max_w_full();
            }
            text.min_w_0().child(OverflowText(
                self.content,
                TextOverflowMode::Wrap {
                    preserve_spaces,
                    word_break: self.word_break.unwrap_or_default(),
                    limit: self.line_clamp,
                    horizontal_ellipsis: self.ellipsis,
                },
                selection,
            ))
        } else if let Some(limit) = self.line_clamp {
            text.overflow_hidden()
                .min_w_0()
                .max_w_full()
                .child(OverflowText(
                    self.content,
                    TextOverflowMode::Clamp(limit),
                    selection,
                ))
        } else if matches!(selection, Selection::Off) {
            text.child(self.content)
        } else {
            text.child(SelectableText::new(None, self.content))
        }
    }
}

#[derive(Clone, Copy)]
enum TextOverflowMode {
    SingleLine {
        ellipsis: bool,
    },
    Clamp(usize),
    Wrap {
        preserve_spaces: bool,
        word_break: TextWordBreak,
        limit: Option<usize>,
        horizontal_ellipsis: bool,
    },
}

enum Selection {
    Off,
    Anonymous,
    Named(ElementId),
}

struct OverflowText(SharedString, TextOverflowMode, Selection);

pub fn ellipsized_text(text: SharedString) -> impl IntoElement {
    OverflowText(
        collapse_html_whitespace(text),
        TextOverflowMode::SingleLine { ellipsis: true },
        Selection::Off,
    )
}

pub(crate) fn selectable_ellipsized_text(
    id: impl Into<ElementId>,
    text: SharedString,
) -> impl IntoElement {
    OverflowText(
        collapse_html_whitespace(text),
        TextOverflowMode::SingleLine { ellipsis: true },
        Selection::Named(id.into()),
    )
}

pub fn selectable_styled_text(id: impl Into<ElementId>, text: StyledText) -> impl IntoElement {
    SelectableText::styled(id.into(), text)
}

/// Ranges use UTF-8 byte offsets, and activation receives the range's original index.
pub fn selectable_styled_links(
    id: impl Into<ElementId>,
    text: StyledText,
    ranges: Vec<Range<usize>>,
    on_activate: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    SelectableText::linked(id.into(), text, ranges, on_activate)
}

/// Builds linked text with the original index of the hovered range, if any.
pub fn selectable_styled_links_with_hover(
    id: impl Into<ElementId>,
    ranges: Vec<Range<usize>>,
    build: impl FnOnce(Option<usize>) -> StyledText + 'static,
    on_activate: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    HoverableStyledLinks {
        id: id.into(),
        ranges,
        build: Box::new(build),
        activate: Box::new(on_activate),
    }
}

type StyledLinkAction = Box<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(gpui::IntoElement)]
struct HoverableStyledLinks {
    id: ElementId,
    ranges: Vec<Range<usize>>,
    build: Box<dyn FnOnce(Option<usize>) -> StyledText>,
    activate: StyledLinkAction,
}

impl RenderOnce for HoverableStyledLinks {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hover = window.use_keyed_state(self.id.clone(), cx, |_, _| LinkHover::default());
        let text = (self.build)(hover.read(cx).index);
        SelectableText::linked(self.id, text, self.ranges, self.activate).track_hover(hover)
    }
}

pub(crate) fn selectable_wrapped_text(
    id: impl Into<ElementId>,
    text: SharedString,
    word_break: TextWordBreak,
) -> impl IntoElement {
    OverflowText(
        text,
        TextOverflowMode::Wrap {
            preserve_spaces: false,
            word_break,
            limit: None,
            horizontal_ellipsis: false,
        },
        Selection::Named(id.into()),
    )
}

#[derive(Default)]
struct OverflowLayout {
    width: Option<Pixels>,
    size: Size<Pixels>,
    line_height: Pixels,
    lines: Vec<WrappedLine>,
    shaped_lines: Vec<SingleLineLayout>,
    source: ClipboardSource,
}

#[derive(Default)]
struct ClipboardSource {
    text: SharedString,
    lines: Vec<Range<usize>>,
}

impl ClipboardSource {
    fn new(mut text: SharedString, lines: Vec<Range<usize>>) -> Self {
        if let Some(end) = lines.last().map(|line| line.end)
            && end < text.len()
        {
            text = text[..end].to_owned().into();
        }
        Self { text, lines }
    }
}

struct SingleLineLayout {
    full: ShapedLine,
    ellipsis: Option<(ShapedLine, Pixels)>,
    rtl: bool,
}

impl SingleLineLayout {
    fn new(
        text: &str,
        width: Option<Pixels>,
        rtl: bool,
        ltr_end: bool,
        shape: &impl Fn(&str) -> ShapedLine,
    ) -> Self {
        let mark = if rtl { '\u{200f}' } else { '\u{200e}' };
        let suffix = if ltr_end { "\u{200e}" } else { "" };
        let full = shape(&format!("{mark}{text}{suffix}"));
        let ellipsis = width.filter(|width| full.width > *width).map(|width| {
            let marker = shape("…");
            let glyphs = full.runs.iter().flat_map(|run| &run.glyphs);
            let edge = visual_ellipsis_edge(
                full.width,
                width - marker.width,
                rtl,
                glyphs.map(|glyph| (glyph.index, glyph.position.x)),
            );
            (marker, edge)
        });
        Self {
            full,
            ellipsis,
            rtl,
        }
    }

    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        line_height: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) {
        let top = bounds.top();
        if let Some((marker, edge)) = &self.ellipsis {
            let (left, clip_left, clip_right, marker_x) = if self.rtl {
                let left = bounds.right() - self.full.width;
                let cut = left + *edge;
                (left, cut, bounds.right(), cut - marker.width)
            } else {
                let cut = bounds.left() + *edge;
                (bounds.left(), bounds.left(), cut, cut)
            };
            let clip = Bounds::new(
                point(clip_left, top),
                size(clip_right - clip_left, line_height),
            );
            let outer = Bounds::new(bounds.origin, size(bounds.size.width, line_height));
            window.with_content_mask(Some(ContentMask { bounds: outer }), |window| {
                window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
                    paint_shaped_line(&self.full, point(left, top), line_height, window, cx);
                });
                paint_shaped_line(marker, point(marker_x, top), line_height, window, cx);
            });
        } else {
            let free = bounds.size.width - self.full.width;
            let x = bounds.left()
                + match window.text_style().text_align {
                    TextAlign::Left => Pixels::ZERO,
                    TextAlign::Center => free / 2.0,
                    TextAlign::Right => free,
                };
            paint_shaped_line(&self.full, point(x, top), line_height, window, cx);
        }
    }
}

fn paint_shaped_line(
    line: &ShapedLine,
    origin: gpui::Point<Pixels>,
    line_height: Pixels,
    window: &mut Window,
    cx: &mut App,
) {
    let _ = line.paint_background(origin, line_height, window, cx);
    let _ = line.paint(origin, line_height, window, cx);
}

impl IntoElement for OverflowText {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for OverflowText {
    type RequestLayoutState = Rc<RefCell<OverflowLayout>>;
    type PrepaintState = Option<SelectionPaint>;

    fn id(&self) -> Option<ElementId> {
        if let Selection::Named(id) = &self.2 {
            Some(id.clone())
        } else {
            None
        }
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let text = self.0.clone();
        let mode = self.1;
        let rtl = direction(cx).is_rtl();
        let style = window.text_style();
        let layout = Rc::new(RefCell::new(OverflowLayout::default()));
        let measured = layout.clone();
        let id = window.request_measured_layout(
            Default::default(),
            move |known, available, window, _| {
                let width = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                });
                let cached = measured.borrow();
                if cached.width == width && !cached.is_empty() {
                    return cached.size;
                }
                drop(cached);
                let next = shape_overflow(text.clone(), mode, width, rtl, &style, window);
                let result = next.size;
                *measured.borrow_mut() = next;
                result
            },
        );
        (id, layout)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<SelectionPaint> {
        let mut layout = layout.borrow_mut();
        let width = Some(bounds.size.width);
        if layout.width != width && (layout.size.width != bounds.size.width || layout.is_empty()) {
            *layout = shape_overflow(
                self.0.clone(),
                self.1,
                width,
                direction(cx).is_rtl(),
                &window.text_style(),
                window,
            );
        }
        if matches!(self.2, Selection::Off) || !selection_enabled(cx) {
            return None;
        }
        let geometry = layout.selection_geometry(
            bounds,
            window.text_style().text_align,
            direction(cx).is_rtl(),
        );
        SelectionPaint::prepaint(id, bounds, geometry, window, cx)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        selection: &mut Option<SelectionPaint>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let layout = layout.borrow();
        if let Some(selection) = selection {
            selection.paint(window, cx);
        }
        if !layout.shaped_lines.is_empty() {
            let mut line_bounds = bounds;
            for line in &layout.shaped_lines {
                line.paint(line_bounds, layout.line_height, window, cx);
                line_bounds.origin.y += layout.line_height;
            }
            return;
        }
        let align = window.text_style().text_align;
        let mut origin = bounds.origin;
        for line in &layout.lines {
            let _ =
                line.paint_background(origin, layout.line_height, align, Some(bounds), window, cx);
            let _ = line.paint(origin, layout.line_height, align, Some(bounds), window, cx);
            origin.y += line.size(layout.line_height).height;
        }
    }
}

fn shape_overflow(
    text: SharedString,
    mode: TextOverflowMode,
    width: Option<Pixels>,
    rtl: bool,
    style: &TextStyle,
    window: &Window,
) -> OverflowLayout {
    let mode = match mode {
        TextOverflowMode::Clamp(limit) if rtl => TextOverflowMode::Wrap {
            preserve_spaces: true,
            word_break: TextWordBreak::Normal,
            limit: Some(limit),
            horizontal_ellipsis: false,
        },
        mode => mode,
    };
    let rem_size = window.rem_size();
    let font_size = style.font_size.to_pixels(rem_size);
    let line_height = style.line_height.to_pixels(font_size.into(), rem_size);
    let text_system = window.text_system();
    let shape = |text: &str| {
        text_system.shape_line(
            text.to_owned().into(),
            font_size,
            &[style.to_run(text.len())],
            None,
        )
    };
    if let TextOverflowMode::SingleLine { ellipsis } = mode {
        let ellipsis_width = width.filter(|_| ellipsis);
        return OverflowLayout::from_shaped_lines(
            [SingleLineLayout::new(
                &text,
                ellipsis_width,
                rtl,
                false,
                &shape,
            )],
            ClipboardSource::new(text.clone(), vec![0..text.len()]),
            width,
            line_height,
        );
    }
    if let TextOverflowMode::Wrap {
        preserve_spaces,
        word_break,
        limit,
        horizontal_ellipsis,
    } = mode
    {
        let text = if preserve_spaces {
            text.replace("\r\n", "\n").replace('\r', "\n").into()
        } else {
            collapse_html_whitespace(text)
        };
        let line_limit = limit.unwrap_or(usize::MAX);
        let mut source_lines = wrapping::wrap(
            &text,
            width,
            preserve_spaces,
            word_break,
            line_limit.saturating_add(1),
            &shape,
        );
        let truncated = source_lines.len() > line_limit;
        source_lines.truncate(line_limit);
        let mut lines = source_lines
            .iter()
            .map(|range| text[range.clone()].to_owned())
            .collect::<Vec<_>>();
        if truncated && let Some(tail) = lines.last_mut() {
            if let Some(width) = width {
                let offsets = wrapping::cluster_offsets(&shape(tail));
                *tail =
                    fitting_ellipsis(tail, &offsets, |candidate| shape(candidate).width <= width);
            } else {
                tail.push('…');
            }
            if let Some(source_tail) = source_lines.last_mut() {
                source_tail.end = source_tail.start + tail.len() - '…'.len_utf8();
            }
        }
        if horizontal_ellipsis || rtl {
            let ellipsis_width = width.filter(|_| horizontal_ellipsis);
            let bidi = rtl.then(|| BidiInfo::new(&text, Some(Level::rtl())));
            let lines = lines
                .iter()
                .zip(&source_lines)
                .map(|(line, source)| {
                    let ltr_end = bidi
                        .as_ref()
                        .is_some_and(|bidi| resolves_ltr_line_end(line, source, &bidi.levels));
                    SingleLineLayout::new(line, ellipsis_width, rtl, ltr_end, &shape)
                })
                .collect::<Vec<_>>();
            let source = ClipboardSource::new(text, source_lines);
            return OverflowLayout::from_shaped_lines(lines, source, width, line_height);
        }
        let source = ClipboardSource::new(text, source_lines);
        let text: SharedString = lines.join("\n").into();
        let visible = text_system
            .shape_text(
                text.clone(),
                font_size,
                &[style.to_run(text.len())],
                None,
                None,
            )
            .unwrap_or_default();
        return OverflowLayout::new(visible.into_iter().collect(), source, width, line_height);
    }
    let TextOverflowMode::Clamp(limit) = mode else {
        unreachable!();
    };
    let lines = text_system
        .shape_text(
            text.clone(),
            font_size,
            &[style.to_run(text.len())],
            width,
            Some(limit.saturating_add(1)),
        )
        .unwrap_or_default();
    let count = lines.len();
    let mut remaining = limit;
    let mut visible = Vec::new();
    let mut source_lines = Vec::new();
    let mut offset = 0;

    for (index, line) in lines.into_iter().enumerate() {
        let wraps = line.wrap_boundaries();
        let visual_lines = wraps.len() + 1;
        if visual_lines < remaining || (visual_lines == remaining && index + 1 == count) {
            source_lines.push(offset..offset + line.text.len());
            offset += line.text.len() + 1;
            visible.push(line);
            remaining -= visual_lines;
            continue;
        }

        // GPUI returns the remaining glyphs on the last wrapped line when a clamp is set.
        let mut paragraph = String::new();
        let mut start = 0;
        for boundary in wraps.iter().take(remaining - 1) {
            let end = line.runs()[boundary.run_ix].glyphs[boundary.glyph_ix].index;
            paragraph.push_str(line.text.get(start..end).unwrap_or_default());
            paragraph.push('\n');
            source_lines.push(offset + start..offset + end);
            start = end;
        }
        let end = wraps
            .get(remaining - 1)
            .map_or(line.text.len(), |boundary| {
                line.runs()[boundary.run_ix].glyphs[boundary.glyph_ix].index
            });
        let tail = line.text.get(start..end).unwrap_or_default();
        let tail = tail.trim_end_matches([' ', '\t', '\r', '\x0c']);
        let tail = if let Some(width) = width {
            let offsets = wrapping::cluster_offsets(&shape(tail));
            fitting_ellipsis(tail, &offsets, |candidate| shape(candidate).width <= width)
        } else {
            format!("{tail}…")
        };
        source_lines.push(offset + start..offset + start + tail.len() - '…'.len_utf8());
        paragraph.push_str(&tail);
        let tail = text_system
            .shape_text(
                paragraph.clone().into(),
                font_size,
                &[style.to_run(paragraph.len())],
                None,
                None,
            )
            .unwrap_or_default();
        visible.extend(tail);
        break;
    }

    OverflowLayout::new(
        visible,
        ClipboardSource::new(text, source_lines),
        width,
        line_height,
    )
}

fn resolves_ltr_line_end(line: &str, source: &Range<usize>, levels: &[Level]) -> bool {
    if line.len() != source.len() {
        return false;
    }
    line.trim_end_matches([' ', '\t'])
        .char_indices()
        .next_back()
        .is_some_and(|(offset, character)| {
            matches!(
                bidi_class(character),
                BidiClass::ON | BidiClass::ES | BidiClass::ET | BidiClass::CS
            ) && levels[source.start + offset].is_ltr()
        })
}

impl OverflowLayout {
    fn selection_geometry(
        &self,
        mut bounds: Bounds<Pixels>,
        align: TextAlign,
        rtl: bool,
    ) -> Geometry {
        let prefix = '\u{200e}'.len_utf8();
        let mut geometry = Geometry::new(self.source.text.clone());
        if self.shaped_lines.is_empty() {
            for (line, source) in self.lines.iter().zip(&self.source.lines) {
                geometry.push_wrapped(
                    line,
                    &line.text,
                    source.clone(),
                    bounds,
                    self.line_height,
                    align,
                    rtl,
                );
                bounds.origin.y += line.size(self.line_height).height;
            }
            return geometry;
        }

        for (line, source) in self.shaped_lines.iter().zip(&self.source.lines) {
            let free = bounds.size.width - line.full.width;
            let (left, clip) = if let Some((_, edge)) = &line.ellipsis {
                if line.rtl {
                    let left = bounds.right() - line.full.width;
                    (left, left + *edge..bounds.right())
                } else {
                    (bounds.left(), bounds.left()..bounds.left() + *edge)
                }
            } else {
                let left = bounds.left()
                    + match align {
                        TextAlign::Left => Pixels::ZERO,
                        TextAlign::Center => free / 2.0,
                        TextAlign::Right => free,
                    };
                (left, left..left + line.full.width)
            };
            geometry.push_shaped(
                &line.full,
                prefix,
                source.clone(),
                point(left, bounds.top()),
                clip,
                self.line_height,
                line.rtl,
            );
            bounds.origin.y += self.line_height;
        }
        geometry
    }

    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.shaped_lines.is_empty()
    }

    fn from_shaped_lines(
        lines: impl IntoIterator<Item = SingleLineLayout>,
        source: ClipboardSource,
        width: Option<Pixels>,
        line_height: Pixels,
    ) -> Self {
        let shaped_lines: Vec<_> = lines.into_iter().collect();
        let measured_width = shaped_lines
            .iter()
            .map(|line| {
                if line.ellipsis.is_some() {
                    width.unwrap_or_default()
                } else {
                    line.full.width.ceil()
                }
            })
            .fold(Pixels::ZERO, Pixels::max);
        Self {
            width,
            size: size(measured_width, line_height * shaped_lines.len()),
            line_height,
            lines: Vec::new(),
            shaped_lines,
            source,
        }
    }

    fn new(
        lines: Vec<WrappedLine>,
        source: ClipboardSource,
        width: Option<Pixels>,
        line_height: Pixels,
    ) -> Self {
        let size = lines
            .iter()
            .fold(Size::<Pixels>::default(), |bounds, line| {
                let line = line.size(line_height);
                size(
                    bounds.width.max(line.width).ceil(),
                    bounds.height + line.height,
                )
            });
        Self {
            size,
            width,
            line_height,
            lines,
            shaped_lines: Vec::new(),
            source,
        }
    }
}

fn visual_ellipsis_edge(
    width: Pixels,
    available: Pixels,
    rtl: bool,
    glyphs: impl IntoIterator<Item = (usize, Pixels)>,
) -> Pixels {
    let mut cluster_starts = HashMap::<usize, Pixels>::new();
    for (index, x) in glyphs {
        cluster_starts
            .entry(index)
            .and_modify(|start| *start = (*start).min(x))
            .or_insert(x);
    }
    let (first, fitting) = cluster_starts
        .into_values()
        .map(|start| if rtl { width - start } else { start })
        .chain([width])
        .filter(|distance| *distance > Pixels::ZERO)
        .fold((width, Pixels::ZERO), |(first, fitting), distance| {
            let fitting = if distance <= available {
                fitting.max(distance)
            } else {
                fitting
            };
            (first.min(distance), fitting)
        });
    let visible = if fitting > Pixels::ZERO {
        fitting
    } else {
        first
    };
    if rtl { width - visible } else { visible }
}

pub(crate) fn collapse_html_whitespace(text: SharedString) -> SharedString {
    let collapsible = [' ', '\t', '\n', '\r', '\x0c'];
    if text.starts_with(collapsible)
        || text.ends_with(collapsible)
        || text.contains(['\t', '\n', '\r', '\x0c'])
        || text.contains("  ")
    {
        text.split(collapsible)
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
            .into()
    } else {
        text
    }
}

fn fitting_ellipsis(line: &str, offsets: &[usize], fits: impl Fn(&str) -> bool) -> String {
    let candidate = |end| {
        format!(
            "{}…",
            line.get(..end)
                .unwrap_or_default()
                .trim_end_matches([' ', '\t', '\r', '\x0c'])
        )
    };
    let fitting = offsets.partition_point(|end| fits(&candidate(*end)));
    candidate(offsets.get(fitting.saturating_sub(1)).copied().unwrap_or(0))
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
    use gpui::px;

    #[test]
    fn rtl_wrapped_line_end_uses_paragraph_punctuation_direction() {
        let text = "With text utility (ellipsisLines=true, style: WebkitLineClamp: 3)";
        let levels = BidiInfo::new(text, Some(Level::rtl())).levels;
        let split = text.find(" WebkitLineClamp").unwrap();
        let first = 0..split;
        let last = split + 1..text.len();
        assert!(resolves_ltr_line_end(&text[first.clone()], &first, &levels));
        assert!(resolves_ltr_line_end(&text[last.clone()], &last, &levels));

        let text = "Page's background.";
        let levels = BidiInfo::new(text, Some(Level::rtl())).levels;
        assert!(!resolves_ltr_line_end(text, &(0..text.len()), &levels));
    }

    #[test]
    fn ellipsis_reserves_width_and_keeps_shaped_clusters_together() {
        let line = "a 👩‍🚀 x";
        let emoji_end = "a 👩‍🚀".len();
        let offsets = [0, 1, 2, emoji_end, emoji_end + 1, line.len()];

        assert_eq!(
            fitting_ellipsis(line, &offsets, |text| text.len() <= "a 👩‍🚀…".len()),
            "a 👩‍🚀…"
        );
        assert_eq!(
            fitting_ellipsis(line, &offsets, |text| text.len() <= "a …".len()),
            "a…"
        );
        assert_eq!(fitting_ellipsis(line, &offsets, |_| false), "…");
    }

    #[test]
    fn single_line_ellipsis_keeps_whole_clusters_from_the_visual_start() {
        let glyphs = [
            (8, px(0.0)),
            (6, px(12.0)),
            (6, px(20.0)),
            (3, px(24.0)),
            (4, px(35.0)),
        ];
        assert_eq!(
            visual_ellipsis_edge(px(44.0), px(26.0), true, glyphs),
            px(24.0)
        );
        assert_eq!(
            visual_ellipsis_edge(px(44.0), px(33.0), true, glyphs),
            px(12.0)
        );
        assert_eq!(
            visual_ellipsis_edge(px(44.0), px(5.0), true, glyphs),
            px(35.0)
        );
        assert_eq!(
            visual_ellipsis_edge(px(44.0), px(21.0), false, glyphs),
            px(12.0)
        );
        assert_eq!(
            visual_ellipsis_edge(px(44.0), px(1.0), false, glyphs),
            px(12.0)
        );
    }

    #[test]
    fn single_line_ellipsis_collapses_line_breaks_and_preserves_nbsp() {
        assert_eq!(
            collapse_html_whitespace(" \tFirst\r\n line\u{00a0}part\n".into()).as_ref(),
            "First line\u{00a0}part"
        );
    }

    #[test]
    fn all_variants_exist_in_the_typography_scale() {
        let theme = Theme::light();
        let mut known: Vec<&str> = theme
            .typography
            .all()
            .iter()
            .map(|(name, _)| *name)
            .collect();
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
