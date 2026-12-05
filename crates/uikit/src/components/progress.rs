//! Gravity [`Progress`] — linear progress bars, single-value and stacked.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `Progress/` (`Progress.tsx`, `Progress.scss`,
//! `ProgressWithValue.tsx`, `ProgressWithStack.tsx`, `ProgressStackItem.tsx`): sizes
//! `xs`/`s`/`m` (4/10/20 px tall, radius `--g-border-radius-xs` = 3 px, empty track
//! `base-generic`), themes `default`/`success`/`warning`/`danger`/`info`/`misc` (the
//! `base-*-medium` tokens), inner text (`body-short`, 10 px side padding) shown on `m` only,
//! the animated loading stripes, and multi-segment stacked bars with optional per-segment
//! content.
//!
//! # Deviations from the web component
//!
//! * Gravity draws the centred label twice — an empty-track layer under the fill and a
//!   clipped filled layer inside it — so `--g-progress-empty-text-color` and
//!   `--g-progress-filled-text-color` can differ. This port paints a single label above the
//!   bar (`text-primary` by default, overridable with [`Progress::text_color`]); both Gravity
//!   defaults are `text-primary`, so the default rendering is identical.
//! * `colorStops`/`colorStopsValue` theme breakpoints are not implemented; custom colours can be
//!   given directly through [`Progress::color`] / [`ProgressStackItem::color`] (the equivalent of
//!   the `--g-progress-filled-background-color` CSS variable, e.g. in Gravity's "Custom" story).
//! * CSS transitions (0.6 s transform/width/background easing) and `prefers-reduced-motion` are
//!   not reproduced; value changes are immediate, as elsewhere in this port.
//! * The `title` attribute of stack items has no GPUI equivalent.

use gpui::{
    App, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px, relative,
};

use crate::components::loading::LoadingStripes;
use crate::styling::{h_flex, with_alpha_value};
use crate::theme::{ActiveTheme, Theme};
use crate::typography::{TextStyled, TextVariant};

/// The colour theme of a [`Progress`] or a [`ProgressStackItem`], mirroring Gravity's `theme`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressTheme {
    /// Grey (`base-neutral-medium`). The default.
    #[default]
    Default,
    /// Green (`base-positive-medium`).
    Success,
    /// Yellow (`base-warning-medium`).
    Warning,
    /// Red (`base-danger-medium`).
    Danger,
    /// Blue (`base-info-medium`).
    Info,
    /// Slate (`base-misc-medium`).
    Misc,
}

impl ProgressTheme {
    /// All themes, in the order Gravity's stories document them.
    pub const ALL: [Self; 6] = [
        Self::Default,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Info,
        Self::Misc,
    ];

    /// The Gravity CSS modifier name, e.g. `"success"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
            Self::Misc => "misc",
        }
    }

    /// The filled-bar colour (`--_--filled-background-color`).
    pub fn filled_color(self, theme: &Theme) -> Hsla {
        let color = &theme.color;
        match self {
            Self::Default => color.base_neutral_medium.into(),
            Self::Success => color.base_positive_medium.into(),
            Self::Warning => color.base_warning_medium.into(),
            Self::Danger => color.base_danger_medium.into(),
            Self::Info => color.base_info_medium.into(),
            Self::Misc => color.base_misc_medium.into(),
        }
    }
}

/// The size of a [`Progress`], mirroring Gravity's `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressSize {
    /// 4 px tall (`$progress-xs-height`); the inner text is hidden.
    Xs,
    /// 10 px tall (`$progress-s-height`); the inner text is hidden.
    S,
    /// 20 px tall (`$progress-m-height`) with the inner text. The default.
    #[default]
    M,
}

impl ProgressSize {
    /// All sizes, smallest first.
    pub const ALL: [Self; 3] = [Self::Xs, Self::S, Self::M];

    /// The Gravity CSS modifier name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::S => "s",
            Self::M => "m",
        }
    }

    /// The bar height in pixels.
    pub fn height(self) -> Pixels {
        match self {
            Self::Xs => px(4.0),
            Self::S => px(10.0),
            Self::M => px(20.0),
        }
    }
}

/// One segment of a stacked [`Progress`] (Gravity's `Stack` item).
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressStackItem {
    value: f32,
    theme: ProgressTheme,
    color: Option<Hsla>,
    loading: bool,
    content: Option<SharedString>,
}

impl ProgressStackItem {
    /// A segment `value` percent wide, in the default theme.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            theme: ProgressTheme::Default,
            color: None,
            loading: false,
            content: None,
        }
    }

    /// The segment colour theme.
    pub fn theme(mut self, theme: ProgressTheme) -> Self {
        self.theme = theme;
        self
    }

    /// An explicit segment colour (Gravity's `color` property /
    /// `--g-progress-filled-background-color`).
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Adds Gravity's animated diagonal loading stripes to the segment.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Text rendered inside the segment (`text-light-primary`, centred).
    pub fn content(mut self, content: impl Into<SharedString>) -> Self {
        self.content = Some(content.into());
        self
    }
}

/// A linear progress bar.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Progress, ProgressTheme};
/// # fn build() -> impl gpui::IntoElement {
/// Progress::new("upload")
///     .value(42.0)
///     .theme(ProgressTheme::Success)
///     .text("42%")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Progress {
    id: SharedString,
    value: Option<f32>,
    theme: ProgressTheme,
    size: ProgressSize,
    text: Option<SharedString>,
    text_color: Option<Hsla>,
    loading: bool,
    color: Option<Hsla>,
    stack: Option<Vec<ProgressStackItem>>,
}

impl Progress {
    /// An empty progress bar at the default `m` size.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: None,
            theme: ProgressTheme::Default,
            size: ProgressSize::M,
            text: None,
            text_color: None,
            loading: false,
            color: None,
            stack: None,
        }
    }

    /// The progress value, 0..=100. With a [`Progress::stack`] it is the stack's max value.
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    /// The filled-bar theme (Gravity `theme`, default `default`).
    pub fn theme(mut self, theme: ProgressTheme) -> Self {
        self.theme = theme;
        self
    }

    /// The bar size (Gravity `size`, default `m`). Only `m` shows the inner text.
    pub fn size(mut self, size: ProgressSize) -> Self {
        self.size = size;
        self
    }

    /// The centred label inside the bar (Gravity `text`).
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Overrides the label colour (default `text-primary`).
    pub fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.text_color = Some(color.into());
        self
    }

    /// Adds Gravity's animated diagonal loading stripes to the filled part.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Overrides the filled-bar colour (`--g-progress-filled-background-color`).
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Renders a stacked bar instead of a single value. Each segment is `value` percent wide.
    pub fn stack(mut self, items: impl IntoIterator<Item = ProgressStackItem>) -> Self {
        self.stack = Some(items.into_iter().collect());
        self
    }
}

/// Gravity's animated loading stripes: white 30 % (`@mixin loading` default) over the fill.
fn loading_stripes(theme: &Theme, id: &str) -> impl IntoElement {
    LoadingStripes::new(with_alpha_value(theme.color.text_light_primary, 0.3))
        .id(ElementId::Name(format!("{id}-loading").into()))
        .animated()
}

impl RenderOnce for Progress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let height = self.size.height();
        // `g-progress`: relative, overflow hidden, 3px radius, base-generic track.
        let mut root = div()
            .relative()
            .w_full()
            .h(height)
            .overflow_hidden()
            .rounded(theme.radius.xs)
            .bg(theme.color.base_generic);

        let text_color = self
            .text_color
            .unwrap_or_else(|| theme.color.text_primary.into());

        if let Some(stack) = self.stack {
            // `g-progress__stack`: flush segments; the optional `value` shifts the whole stack
            // left the same way Gravity translates it by `getOffset(value)` percent.
            let offset = self
                .value
                .map(|value| if value < 100.0 { value - 100.0 } else { 0.0 })
                .unwrap_or(0.0);
            let mut row = h_flex().h_full().w_full().flex_wrap();
            for (index, item) in stack.into_iter().enumerate() {
                let fill = item.color.unwrap_or_else(|| item.theme.filled_color(theme));
                let mut segment = div()
                    .relative()
                    .flex_shrink_0()
                    .h_full()
                    .w(relative((item.value / 100.0).clamp(0.0, 1.0)))
                    .overflow_hidden()
                    .bg(fill);
                if item.loading {
                    segment =
                        segment.child(loading_stripes(theme, &format!("{}-{index}", self.id)));
                }
                if let Some(content) = item.content {
                    segment = segment.child(
                        div()
                            .w_full()
                            .h_full()
                            .text_align(gpui::TextAlign::Center)
                            .text_variant(TextVariant::Body1, theme)
                            .line_height(height)
                            .text_color(theme.color.text_light_primary)
                            .child(content),
                    );
                }
                row = row.child(segment);
            }
            let stack = div()
                .absolute()
                .top(px(0.0))
                .left(relative(offset / 100.0))
                .h_full()
                .w_full()
                .child(row);
            root = root.child(stack);
        } else if let Some(value) = self.value {
            // `g-progress__item`: the filled part, here anchored to the left edge instead of
            // being a 100%-wide item translated by `getOffset(value)` percent.
            let fill = self.color.unwrap_or_else(|| self.theme.filled_color(theme));
            let mut item = div()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .h_full()
                .w(relative((value / 100.0).clamp(0.0, 1.0)))
                .overflow_hidden()
                .bg(fill);
            if self.loading {
                item = item.child(loading_stripes(theme, &self.id));
            }
            root = root.child(item);
        }

        // `g-progress__text`: `body-short`, 10px side padding, only shown at size `m`.
        if self.size == ProgressSize::M {
            if let Some(text) = self.text {
                root = root.child(
                    div()
                        .absolute()
                        .inset_0()
                        .px(px(10.0))
                        .text_align(gpui::TextAlign::Center)
                        .text_variant(TextVariant::BodyShort, theme)
                        .line_height(height)
                        .text_color(text_color)
                        .child(text),
                );
            }
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    #[test]
    fn sizes_match_gravity() {
        assert_eq!(ProgressSize::Xs.height(), px(4.0));
        assert_eq!(ProgressSize::S.height(), px(10.0));
        assert_eq!(ProgressSize::M.height(), px(20.0));
        assert_eq!(ProgressSize::ALL.len(), 3);
        assert_eq!(ProgressSize::default(), ProgressSize::M);
        assert_eq!(ProgressSize::M.name(), "m");
    }

    #[test]
    fn themes_resolve_filled_colors() {
        let theme = Theme::light();
        for progress_theme in ProgressTheme::ALL {
            let _ = progress_theme.filled_color(&theme);
            assert!(!progress_theme.name().is_empty());
        }
        assert_eq!(ProgressTheme::default(), ProgressTheme::Default);
        assert_eq!(ProgressTheme::Misc.name(), "misc");
    }

    #[test]
    fn stack_items_are_configurable() {
        let item = ProgressStackItem::new(25.0)
            .theme(ProgressTheme::Success)
            .content("25%")
            .loading(true);
        assert_eq!(item.value, 25.0);
        assert_eq!(item.theme, ProgressTheme::Success);
        assert!(item.loading);
        assert_eq!(
            item.content.as_ref().map(|value| value.as_str()),
            Some("25%")
        );
    }
}
