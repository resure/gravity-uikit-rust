//! Gravity [`Skeleton`] — placeholder shapes shown while content loads.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `Skeleton/` (`Skeleton.tsx` + `Skeleton.scss`):
//! `rect`/`square`/`circle`/`text` variants, five sizes (`xs`…`xl` = 20/24/28/36/44 px tall with
//! the matching radii), and `gradient`/`pulse`/`none` animations.
//!
//! The default gradient sweeps across the shape in 1.2 seconds. Reduced motion holds the
//! gradient in place. Gravity's explicit pulse animation still runs at 1.5 seconds.
//!
//! # Deviations from the web component
//!
//! * Percentage dimensions use fractions of the parent through `width_fraction` and
//!   `height_fraction`.
//! * `--g-skeleton-background-color` is exposed as [`Skeleton::background`].
//! * `className`/`style`/`data-qa` DOM passthroughs have no GPUI equivalent.

use std::time::Instant;

use gpui::{
    App, Background, BorderStyle, Bounds, ContentMask, DefiniteLength, ElementId, Hsla,
    IntoElement, Path, PathBuilder, Pixels, RenderOnce, SharedString, Styled, Window, canvas, div,
    linear_color_stop, linear_gradient, point, prelude::*, quad, size,
};

use crate::components::overlay::OverlayEasing;
use crate::theme::{ActiveTheme, control_heights};
use crate::typography::TextVariant;

/// The animation applied to a [`Skeleton`], mirroring Gravity's `animation` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkeletonAnimation {
    /// A sheen sweeping from inline start to inline end (Gravity's default).
    #[default]
    Gradient,
    /// The whole shape fading between 100 % and 50 % opacity.
    Pulse,
    /// No animation.
    None,
}

impl SkeletonAnimation {
    /// All animations, in the order Gravity's stories document them.
    pub const ALL: [Self; 3] = [Self::Gradient, Self::Pulse, Self::None];

    /// The Gravity CSS modifier name, e.g. `"gradient"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Gradient => "gradient",
            Self::Pulse => "pulse",
            Self::None => "none",
        }
    }
}

/// The shape of a [`Skeleton`], mirroring Gravity's `variant` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkeletonVariant {
    /// A rounded rectangle. The default.
    #[default]
    Rect,
    /// A square (width follows the height, `aspect-ratio: 1`).
    Square,
    /// A circle (width follows the height, 50 % radius).
    Circle,
    /// A single line of text: `1em` tall with the leading of the surrounding line box.
    Text,
}

impl SkeletonVariant {
    /// All variants, in the order Gravity's stories document them.
    pub const ALL: [Self; 4] = [Self::Rect, Self::Square, Self::Circle, Self::Text];

    /// The Gravity CSS modifier name, e.g. `"rect"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rect => "rect",
            Self::Square => "square",
            Self::Circle => "circle",
            Self::Text => "text",
        }
    }
}

/// The size of a [`Skeleton`], mirroring Gravity's `size` prop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkeletonSize {
    /// 20 px tall, `xs` radius (`--g-border-radius-xs`).
    Xs,
    /// 24 px tall, `s` radius.
    S,
    /// 28 px tall, `m` radius.
    M,
    /// 36 px tall, `l` radius.
    L,
    /// 44 px tall, `xl` radius.
    Xl,
}

impl SkeletonSize {
    /// All sizes, smallest first.
    pub const ALL: [Self; 5] = [Self::Xs, Self::S, Self::M, Self::L, Self::Xl];

    /// The Gravity CSS modifier name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// Height token (`--_--size`).
    pub fn height(self) -> Pixels {
        match self {
            Self::Xs => control_heights::XS,
            Self::S => control_heights::S,
            Self::M => control_heights::M,
            Self::L => control_heights::L,
            Self::Xl => control_heights::XL,
        }
    }

    /// The matching border radius (`--g-border-radius-*`).
    pub fn radius(self, theme: &crate::theme::Theme) -> Pixels {
        match self {
            Self::Xs => theme.radius.xs,
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }
}

/// A placeholder shape shown while content is loading.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Skeleton, SkeletonSize, SkeletonVariant};
/// # fn build() -> impl gpui::IntoElement {
/// Skeleton::new("avatar-placeholder")
///     .variant(SkeletonVariant::Circle)
///     .size(SkeletonSize::Xl)
/// # }
/// ```
#[derive(IntoElement)]
pub struct Skeleton {
    id: SharedString,
    animation: SkeletonAnimation,
    variant: SkeletonVariant,
    size: Option<SkeletonSize>,
    width: Option<DefiniteLength>,
    height: Option<DefiniteLength>,
    text_variant: Option<TextVariant>,
    background: Option<Hsla>,
}

impl Skeleton {
    /// A rectangular gradient skeleton with a stable `id` (used for the animation state key).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            animation: SkeletonAnimation::Gradient,
            variant: SkeletonVariant::Rect,
            size: None,
            width: None,
            height: None,
            text_variant: None,
            background: None,
        }
    }

    /// The animation (Gravity `animation`, default `gradient`).
    pub fn animation(mut self, animation: SkeletonAnimation) -> Self {
        self.animation = animation;
        self
    }

    /// The shape (Gravity `variant`, default `rect`).
    pub fn variant(mut self, variant: SkeletonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The size: sets both the height and the border radius.
    pub fn size(mut self, size: SkeletonSize) -> Self {
        self.size = Some(size);
        self
    }

    /// The width in pixels; defaults to `100%` of the parent.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into().into());
        self
    }

    /// The height in pixels; defaults to the `size` height.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into().into());
        self
    }

    pub fn width_fraction(mut self, fraction: f32) -> Self {
        self.width = Some(DefiniteLength::Fraction(fraction));
        self
    }

    pub fn height_fraction(mut self, fraction: f32) -> Self {
        self.height = Some(DefiniteLength::Fraction(fraction));
        self
    }

    /// Overrides the surrounding typography used for the `text` variant's line and font size.
    pub fn text_variant(mut self, variant: TextVariant) -> Self {
        self.text_variant = Some(variant);
        self
    }

    /// Overrides the shape colour (`--g-skeleton-background-color`, default `base-generic`).
    pub fn background(mut self, background: impl Into<Hsla>) -> Self {
        self.background = Some(background.into());
        self
    }
}

impl RenderOnce for Skeleton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let background: Hsla = self
            .background
            .unwrap_or_else(|| theme.color.base_generic.into());
        let radius = self
            .size
            .map(|size| size.radius(theme))
            .unwrap_or(theme.radius.s);
        let size_height = self.size.map(|size| size.height().into());
        let mut width = self.width;
        let mut height = self.height.or(size_height);
        let mut margin_y = Pixels::ZERO;
        let aspect = matches!(
            self.variant,
            SkeletonVariant::Square | SkeletonVariant::Circle
        );
        let circle = self.variant == SkeletonVariant::Circle;

        if aspect {
            match (width, height) {
                (None, Some(length @ DefiniteLength::Absolute(_))) => width = Some(length),
                (Some(length @ DefiniteLength::Absolute(_)), None) => height = Some(length),
                (None, None) => {
                    width = Some(Pixels::ZERO.into());
                    height = width;
                }
                _ => {}
            }
        } else if self.variant == SkeletonVariant::Text {
            let (font, line) = if let Some(variant) = self.text_variant {
                let metrics = variant.metrics(theme);
                (metrics.font_size, metrics.line_height)
            } else {
                let style = window.text_style();
                let rem = window.rem_size();
                let font = style.font_size.to_pixels(rem);
                (font, style.line_height.to_pixels(font.into(), rem))
            };
            height = Some(self.height.unwrap_or(font.into()));
            margin_y = (line - font) / 2.0;
        }

        let rtl = crate::theme::direction(cx).is_rtl();
        let reduced_motion = crate::prefers_reduced_motion(cx);
        let animated = self.animation == SkeletonAnimation::Pulse
            || (self.animation == SkeletonAnimation::Gradient && !reduced_motion);
        let start = if animated {
            let id = ElementId::Name(format!("{}-{}", self.id, self.animation.name()).into());
            let start = window.use_keyed_state(id, cx, |_, _| Instant::now());
            Some(*start.read(cx))
        } else {
            None
        };
        let animation = self.animation;
        let mut root = div().relative().mt(margin_y).mb(margin_y).child(
            canvas(
                move |bounds, window, _| {
                    let visible = bounds.size.width > Pixels::ZERO
                        && bounds.size.height > Pixels::ZERO
                        && bounds.intersects(&window.content_mask().bounds);
                    if visible && animated {
                        window.request_animation_frame();
                    }
                    visible
                },
                move |bounds, visible, window, _| {
                    if !visible {
                        return;
                    }
                    let Some(shape) = SkeletonShape::new(bounds, circle, radius) else {
                        return;
                    };
                    let elapsed = start.map_or(0.0, |start| start.elapsed().as_secs_f32());
                    let opacity = if animation == SkeletonAnimation::Pulse {
                        pulse_opacity(elapsed / 1.5)
                    } else {
                        1.0
                    };
                    shape.paint(bounds, background.opacity(opacity), window);
                    if animation == SkeletonAnimation::Gradient {
                        let progress = if reduced_motion {
                            0.5
                        } else {
                            OverlayEasing::EaseOut.at((elapsed / 1.2).fract())
                        };
                        paint_shimmer(bounds, &shape, background, progress, rtl, window);
                    }
                },
            )
            .absolute()
            .inset_0(),
        );
        if aspect {
            root.style().aspect_ratio = Some(1.0);
        } else if width.is_none() {
            root = root.w_full();
        }
        root.when_some(width, |root, width| root.w(width))
            .when_some(height, |root, height| root.h(height))
    }
}

enum SkeletonShape {
    Rounded(Pixels),
    Ellipse(Path<Pixels>),
}

impl SkeletonShape {
    fn new(bounds: Bounds<Pixels>, circle: bool, radius: Pixels) -> Option<Self> {
        if !circle {
            return Some(Self::Rounded(radius));
        }
        if bounds.size.width == bounds.size.height {
            return Some(Self::Rounded(bounds.size.width / 2.0));
        }

        let center = bounds.center();
        let left = point(bounds.left(), center.y);
        let right = point(bounds.right(), center.y);
        let radii = point(bounds.size.width / 2.0, bounds.size.height / 2.0);
        let mut path = PathBuilder::fill();
        path.move_to(left);
        path.arc_to(radii, Pixels::ZERO, false, true, right);
        path.arc_to(radii, Pixels::ZERO, false, true, left);
        path.close();
        path.build().ok().map(Self::Ellipse)
    }

    fn paint(&self, bounds: Bounds<Pixels>, color: impl Into<Background>, window: &mut Window) {
        match self {
            Self::Rounded(radius) => window.paint_quad(quad(
                bounds,
                *radius,
                color,
                Pixels::ZERO,
                Hsla::transparent_black(),
                BorderStyle::Solid,
            )),
            Self::Ellipse(path) => window.paint_path(path.clone(), color),
        }
    }
}

fn shimmer_span(progress: f32, rtl: bool) -> Option<[(f32, f32); 2]> {
    let shift = -1.0 + 2.0 * progress;
    let start = shift.max(0.0);
    let end = (shift + 1.0).min(1.0);
    if end <= start {
        return None;
    }
    Some(if rtl {
        [(1.0 - end, end - shift), (1.0 - start, start - shift)]
    } else {
        [(start, start - shift), (end, end - shift)]
    })
}

fn paint_shimmer(
    bounds: Bounds<Pixels>,
    shape: &SkeletonShape,
    color: Hsla,
    progress: f32,
    rtl: bool,
    window: &mut Window,
) {
    let Some([(start, from), (end, to)]) = shimmer_span(progress, rtl) else {
        return;
    };
    let width = bounds.size.width;
    let clip = ContentMask {
        bounds: Bounds::new(
            bounds.origin + point(width * start, Pixels::ZERO),
            size(width * (end - start), bounds.size.height),
        ),
    };
    let gradient = linear_gradient(
        90.0,
        linear_color_stop(color.opacity(from), start),
        linear_color_stop(color.opacity(to), end),
    );
    window.with_content_mask(Some(clip), |window| shape.paint(bounds, gradient, window));
}

/// `g-skeletonPulse`: opacity 1 → 0.5 at 50 % → 1, linear.
fn pulse_opacity(t: f32) -> f32 {
    let t = t.rem_euclid(1.0);
    1.0 - 0.5 * (1.0 - (2.0 * t - 1.0).abs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;
    use gpui::px;

    #[test]
    fn sizes_match_gravity() {
        let theme = Theme::light();
        assert_eq!(SkeletonSize::Xs.height(), px(20.0));
        assert_eq!(SkeletonSize::S.height(), px(24.0));
        assert_eq!(SkeletonSize::M.height(), px(28.0));
        assert_eq!(SkeletonSize::L.height(), px(36.0));
        assert_eq!(SkeletonSize::Xl.height(), px(44.0));
        assert_eq!(SkeletonSize::Xs.radius(&theme), theme.radius.xs);
        assert_eq!(SkeletonSize::Xl.radius(&theme), theme.radius.xl);
        assert_eq!(SkeletonSize::ALL.len(), 5);
        assert_eq!(SkeletonAnimation::default(), SkeletonAnimation::Gradient);
        assert_eq!(SkeletonVariant::default(), SkeletonVariant::Rect);
    }

    #[test]
    fn shimmer_reverses_both_clip_and_gradient_in_rtl() {
        assert_eq!(shimmer_span(0.25, false), Some([(0.0, 0.5), (0.5, 1.0)]));
        assert_eq!(shimmer_span(0.25, true), Some([(0.5, 1.0), (1.0, 0.5)]));
        assert_eq!(shimmer_span(0.5, true), Some([(0.0, 1.0), (1.0, 0.0)]));
        assert!(shimmer_span(0.0, true).is_none());
        assert!(shimmer_span(1.0, true).is_none());
    }

    #[test]
    fn pulse_is_symmetric() {
        assert!((pulse_opacity(0.0) - 1.0).abs() < f32::EPSILON);
        assert!((pulse_opacity(0.5) - 0.5).abs() < f32::EPSILON);
        assert!((pulse_opacity(1.0) - 1.0).abs() < f32::EPSILON);
    }
}
