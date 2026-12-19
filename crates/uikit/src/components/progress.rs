//! Gravity [`Progress`] — linear progress bars, single-value and stacked.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `Progress/` (`Progress.tsx`, `Progress.scss`,
//! `ProgressWithValue.tsx`, `ProgressWithStack.tsx`, `ProgressStackItem.tsx`): sizes
//! `xs`/`s`/`m` (4/10/20 px tall, radius `--g-border-radius-xs` = 3 px, empty track
//! `base-generic`), themes `default`/`success`/`warning`/`danger`/`info`/`misc` (the
//! `base-*-medium` tokens), inner text (`body-short`, 10 px side padding) shown on `m` only,
//! loading stripes, color stops, right-to-left flow, and stacked segments with optional text.
//! Values and colors use Gravity's 600 ms transition and shortcut interrupted reversals.
//! Reduced motion holds the loading stripes in place.

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, ContentMask, Corners, Div, ElementId, Hsla, IntoElement, Pixels,
    RenderOnce, SharedString, Styled, Window, canvas, div, fill, prelude::*, px, relative,
};

use crate::components::loading::LoadingStripes;
use crate::components::overlay::OverlayEasing;
use crate::components::tooltip::Tooltip;
use crate::styling::{Tween, mix_color, with_alpha_value};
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
    title: Option<SharedString>,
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
            title: None,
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

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// A Gravity `colorStops` entry for a determinate progress bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressColorStop {
    stop: f32,
    theme: ProgressTheme,
    color: Option<Hsla>,
}

impl ProgressColorStop {
    /// The theme through `stop` percent, inclusive. The last entry covers the remaining range.
    pub fn new(stop: f32, theme: ProgressTheme) -> Self {
        Self {
            stop,
            theme,
            color: None,
        }
    }

    /// An explicit fill color for the stop.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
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
    filled_text_color: Option<Hsla>,
    track_color: Option<Hsla>,
    loading: bool,
    rtl: Option<bool>,
    color: Option<Hsla>,
    stack: Option<Vec<ProgressStackItem>>,
    color_stops: Vec<ProgressColorStop>,
    color_stops_value: Option<f32>,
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
            filled_text_color: None,
            track_color: None,
            loading: false,
            rtl: None,
            color: None,
            stack: None,
            color_stops: Vec::new(),
            color_stops_value: None,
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

    /// Overrides the centered label color over the filled track only.
    pub fn filled_text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.filled_text_color = Some(color.into());
        self
    }

    /// Overrides the unfilled track color (`--g-progress-empty-background-color`).
    pub fn track_color(mut self, color: impl Into<Hsla>) -> Self {
        self.track_color = Some(color.into());
        self
    }

    /// Adds Gravity's animated diagonal loading stripes to the filled part.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = Some(rtl);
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

    /// Sets the ordered fill-color breakpoints for a determinate bar.
    pub fn color_stops(mut self, stops: impl IntoIterator<Item = ProgressColorStop>) -> Self {
        self.color_stops = stops.into_iter().collect();
        self
    }

    /// Looks up a color stop at this value without changing how far the bar fills.
    pub fn color_stops_value(mut self, value: f32) -> Self {
        self.color_stops_value = Some(value);
        self
    }

    fn fill_color(&self, value: f32, theme: &Theme) -> Hsla {
        let value = self.color_stops_value.unwrap_or(value);
        let stop = self.color_stops.iter().enumerate().find(|(index, stop)| {
            let lower = if *index > 1 {
                self.color_stops[index - 1].stop
            } else {
                0.0
            };
            let upper = if index + 1 == self.color_stops.len() {
                100.0
            } else {
                stop.stop
            };
            value >= lower && value <= upper
        });
        self.color.unwrap_or_else(|| {
            if let Some((_, stop)) = stop {
                stop.color.unwrap_or_else(|| stop.theme.filled_color(theme))
            } else {
                self.theme.filled_color(theme)
            }
        })
    }
}

fn loading_stripes(
    theme: &Theme,
    id: ElementId,
    animate: bool,
    track_bounds: &Rc<Cell<Bounds<Pixels>>>,
    radius: Pixels,
    translated_rtl: Option<bool>,
) -> AnyElement {
    let stripes = LoadingStripes::new(Hsla::transparent_black())
        .stripe(with_alpha_value(theme.color.text_light_primary, 0.3))
        .track_clip(track_bounds.clone(), radius, translated_rtl)
        .id(id);
    if animate {
        stripes.animated().into_any_element()
    } else {
        stripes.into_any_element()
    }
}

fn segment_fill(
    track_bounds: &Rc<Cell<Bounds<Pixels>>>,
    radius: Pixels,
    color: Hsla,
) -> impl IntoElement {
    let track_bounds = track_bounds.clone();
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                window
                    .paint_quad(fill(track_bounds.get(), color).corner_radii(Corners::all(radius)));
            });
        },
    )
    .absolute()
    .inset_0()
}

fn progress_text(text: SharedString, color: Hsla, theme: &Theme, height: Pixels) -> Div {
    div()
        .h(height)
        .px(px(10.0))
        .text_align(gpui::TextAlign::Center)
        .text_variant(TextVariant::BodyShort, theme)
        .line_height(height)
        .text_color(color)
        .child(text)
}

struct Segment {
    width: f32,
    color: Hsla,
    loading: bool,
    content: Option<SharedString>,
    title: Option<SharedString>,
}

const TRANSITION: Duration = Duration::from_millis(600);

#[derive(Default)]
struct ProgressMotion {
    extent: Tween<f32>,
    segments: Vec<(Tween<f32>, Tween<Hsla>)>,
}

impl<T: Copy + PartialEq> Tween<T> {
    fn sample_progress(
        &mut self,
        target: T,
        now: Instant,
        animate: bool,
        mix: impl Fn(T, T, f32) -> T,
    ) -> (T, bool) {
        self.sample_eased(
            target,
            now,
            TRANSITION,
            animate,
            |t| OverlayEasing::Ease.at(t),
            mix,
        )
    }
}

fn mix_value(from: f32, to: f32, progress: f32) -> f32 {
    from + (to - from) * progress
}

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = self
            .rtl
            .unwrap_or_else(|| crate::theme::direction(cx).is_rtl());
        let theme = cx.theme().clone();
        let height = self.size.height();
        let stacked = self.stack.is_some();
        let mut segments: Vec<_> = if let Some(items) = &self.stack {
            items
                .iter()
                .map(|item| {
                    let finite = item.value.is_finite();
                    Segment {
                        width: if finite {
                            (item.value * 0.01).max(0.0)
                        } else {
                            0.0
                        },
                        color: item
                            .color
                            .unwrap_or_else(|| item.theme.filled_color(&theme)),
                        loading: finite && item.loading,
                        content: item.content.clone().filter(|_| finite),
                        title: item
                            .title
                            .clone()
                            .filter(|title| finite && !title.is_empty()),
                    }
                })
                .collect()
        } else if let Some(value) = self.value.filter(|value| value.is_finite()) {
            vec![Segment {
                width: (value * 0.01).clamp(0.0, 1.0),
                color: self.fill_color(value, &theme),
                loading: self.loading,
                content: None,
                title: None,
            }]
        } else {
            Vec::new()
        };

        let mut extent = if let Some(stack) = &self.stack {
            let value = self
                .value
                .filter(|value| *value != 0.0 && !value.is_nan())
                .unwrap_or_else(|| stack.iter().map(|item| item.value).sum());
            (value * 0.01).clamp(0.0, 1.0)
        } else {
            segments.first().map_or(0.0, |segment| segment.width)
        };
        if extent.is_nan() {
            extent = 1.0;
        }
        let id = ElementId::NamedInteger(self.id.clone(), u64::from(stacked));
        let motion = window.use_keyed_state(id.clone(), cx, |_, _| ProgressMotion::default());
        let now = cx.background_executor().now();
        let motion_enabled = !crate::prefers_reduced_motion(cx);
        let (extent, moving) = motion.update(cx, |motion, _| {
            let animate = motion_enabled
                && (stacked || (!segments.is_empty() && !motion.segments.is_empty()));
            let (extent, mut moving) = motion
                .extent
                .sample_progress(extent, now, animate, mix_value);
            motion
                .segments
                .resize_with(segments.len(), Default::default);
            for (segment, (width, color)) in segments.iter_mut().zip(&mut motion.segments) {
                let (value, changing_width) = if stacked {
                    width.sample_progress(segment.width, now, animate, mix_value)
                } else {
                    (extent, false)
                };
                let (fill, changing_color) =
                    color.sample_progress(segment.color, now, animate, mix_color);
                segment.width = value;
                segment.color = fill;
                moving |= changing_width || changing_color;
            }
            (extent, moving)
        });
        let label = self.text.filter(|_| self.size == ProgressSize::M);
        let text_color = self
            .text_color
            .unwrap_or_else(|| theme.color.text_primary.into());
        let filled_text_color = self.filled_text_color.unwrap_or(text_color);
        let track_bounds = Rc::new(Cell::new(Bounds::default()));
        let measure = track_bounds.clone();
        let radius = theme.radius.xs;
        let mut root = div()
            .id(id)
            .relative()
            .w_full()
            .h(height)
            .overflow_hidden()
            .rounded(radius)
            .bg(self
                .track_color
                .unwrap_or_else(|| theme.color.base_generic.into()))
            .child(
                canvas(
                    move |bounds, window, _| {
                        measure.set(bounds);
                        if moving {
                            crate::styling::request_visible_frame(bounds, window);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .when_some(label.clone(), |root, text| {
                root.child(
                    progress_text(text, text_color, &theme, height)
                        .absolute()
                        .inset_0(),
                )
            });

        let has_fill = stacked || !segments.is_empty();
        if stacked {
            let filler = 1.0 - extent;
            let mut row = div()
                .flex()
                .when(rtl, |row| row.flex_row_reverse())
                .relative()
                .h_full()
                .w_full()
                .flex_wrap()
                .child(div().flex_shrink_0().h_full().w(relative(filler)));
            for (index, segment) in segments.into_iter().enumerate() {
                let segment = div()
                    .id(ElementId::named_usize("progress-stack-item", index))
                    .relative()
                    .flex_shrink_0()
                    .h_full()
                    .w(relative(segment.width))
                    .debug_selector(|| format!("progress-stack-{}-{index}", self.id))
                    .overflow_hidden()
                    .child(segment_fill(&track_bounds, radius, segment.color))
                    .when(segment.loading, |element| {
                        let id = ElementId::NamedInteger("progress-stripes".into(), index as u64);
                        element.child(loading_stripes(
                            &theme,
                            id,
                            motion_enabled,
                            &track_bounds,
                            radius,
                            None,
                        ))
                    })
                    .when_some(segment.title, |element, title| {
                        element.tooltip(move |window, cx| {
                            Tooltip::new(title.clone()).build(window, cx)
                        })
                    })
                    .when_some(segment.content, |element, text| {
                        element.child(
                            div()
                                .w_full()
                                .h_full()
                                .text_align(gpui::TextAlign::Center)
                                .text_variant(TextVariant::Body1, &theme)
                                .line_height(height)
                                .text_color(theme.color.text_light_primary)
                                .child(text),
                        )
                    });
                row = row.child(segment);
            }
            root = root.child(
                div()
                    .absolute()
                    .top_0()
                    .when(rtl, |element| element.right(relative(-filler)))
                    .when(!rtl, |element| element.left(relative(-filler)))
                    .h_full()
                    .w_full()
                    .overflow_hidden()
                    .child(row),
            );
        } else if let Some(segment) = segments.first() {
            root = root.child(
                div()
                    .absolute()
                    .top_0()
                    .when(rtl, Styled::right_0)
                    .when(!rtl, Styled::left_0)
                    .h_full()
                    .w(relative(extent))
                    .debug_selector(|| format!("progress-fill-{}", self.id))
                    .overflow_hidden()
                    .child(segment_fill(&track_bounds, radius, segment.color))
                    .when(segment.loading, |element| {
                        element.child(loading_stripes(
                            &theme,
                            "progress-stripes".into(),
                            motion_enabled,
                            &track_bounds,
                            radius,
                            Some(rtl),
                        ))
                    }),
            );
        }

        let filled_extent = if has_fill { extent } else { 0.0 };
        if let Some(text) = label.filter(|_| filled_extent > 0.0) {
            root = root.child(
                div()
                    .absolute()
                    .top_0()
                    .when(rtl, Styled::right_0)
                    .when(!rtl, Styled::left_0)
                    .h_full()
                    .w(relative(filled_extent))
                    .overflow_hidden()
                    .child(
                        progress_text(text, filled_text_color, &theme, height)
                            .absolute()
                            .top_0()
                            .when(rtl, Styled::right_0)
                            .when(!rtl, Styled::left_0)
                            .w(relative(1.0 / filled_extent)),
                    ),
            );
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

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn progress_fill_follows_the_executor_clock(cx: &mut gpui::TestAppContext) {
        struct Download(f32);
        impl gpui::Render for Download {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(px(200.))
                    .child(Progress::new("download").value(self.0))
                    .child(Progress::new("parts").stack([
                        ProgressStackItem::new(self.0),
                        ProgressStackItem::new(100. - self.0),
                    ]))
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Full));
        let (download, cx) = cx.add_window_view(|_, _| Download(20.));
        cx.run_until_parked();
        download.update(cx, |download, cx| {
            download.0 = 80.;
            cx.notify();
        });
        cx.run_until_parked();
        for (ms, width) in [(0, 40.), (300, 136.3), (300, 160.)] {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            for selector in ["progress-fill-download", "progress-stack-parts-0"] {
                let fill = cx.debug_bounds(selector).unwrap();
                assert!((fill.size.width - px(width)).abs() <= px(1.), "{fill:?}");
            }
        }
        download.update(cx, |download, cx| {
            download.0 = 30.;
            cx.notify();
        });
        cx.run_until_parked();
        cx.update(|_, cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        cx.run_until_parked();
        for (value, expected) in [(30., 60.), (75., 150.)] {
            download.update(cx, |download, cx| {
                download.0 = value;
                cx.notify();
            });
            cx.run_until_parked();
            for selector in ["progress-fill-download", "progress-stack-parts-0"] {
                assert_eq!(cx.debug_bounds(selector).unwrap().size.width, px(expected));
            }
        }
    }

    #[test]
    fn progress_retargets_from_its_current_eased_value() {
        let now = Instant::now();
        let mut tween = Tween::default();
        assert_eq!(
            tween.sample_progress(0.4, now, true, mix_value),
            (0.4, false)
        );
        assert_eq!(
            tween.sample_progress(0.6, now, true, mix_value),
            (0.4, true)
        );
        let halfway = now + TRANSITION / 2;
        let (sample, moving) = tween.sample_progress(0.3, halfway, true, mix_value);
        assert!(moving && (sample - 0.5605).abs() < 0.001);
        assert_eq!(
            tween.sample_progress(0.3, halfway, true, mix_value),
            (sample, true)
        );
        assert_eq!(
            tween.sample_progress(0.3, halfway + TRANSITION, true, mix_value),
            (0.3, false)
        );
    }

    #[test]
    fn progress_reversal_uses_the_css_shortened_duration() {
        let start = Instant::now();
        let mut tween = Tween::default();
        tween.sample_progress(0.4, start, true, mix_value);
        tween.sample_progress(0.6, start, true, mix_value);
        let half = start + TRANSITION / 2;
        let (value, moving) = tween.sample_progress(0.4, half, true, mix_value);
        assert!(moving && (value - 0.5605).abs() < 0.001);
        let end = half + TRANSITION.mul_f64(OverlayEasing::Ease.at(0.5).into());
        assert!(
            tween
                .sample_progress(0.4, end - Duration::from_millis(1), true, mix_value)
                .1
        );
        assert_eq!(
            tween.sample_progress(0.4, end, true, mix_value),
            (0.4, false)
        );
    }

    #[test]
    fn color_stops_are_inclusive_and_can_use_a_separate_lookup_value() {
        let theme = Theme::light();
        let progress = Progress::new("colors").color_stops([
            ProgressColorStop::new(20.0, ProgressTheme::Danger),
            ProgressColorStop::new(50.0, ProgressTheme::Warning),
            ProgressColorStop::new(100.0, ProgressTheme::Success),
        ]);
        assert_eq!(
            progress.fill_color(20.0, &theme),
            ProgressTheme::Danger.filled_color(&theme)
        );
        assert_eq!(
            progress.fill_color(21.0, &theme),
            ProgressTheme::Warning.filled_color(&theme)
        );
        let progress = progress.color_stops_value(100.0);
        assert_eq!(
            progress.fill_color(10.0, &theme),
            ProgressTheme::Success.filled_color(&theme)
        );
    }
}
