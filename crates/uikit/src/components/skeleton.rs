//! Gravity [`Skeleton`] — placeholder shapes shown while content loads.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `Skeleton/` (`Skeleton.tsx` + `Skeleton.scss`):
//! `rect`/`square`/`circle`/`text` variants, five sizes (`xs`…`xl` = 20/24/28/36/44 px tall with
//! the matching radii), and `gradient`/`pulse`/`none` animations.
//!
//! The default `gradient` animation is the only part GPUI cannot express with CSS: a
//! `linear-gradient(90deg, transparent, var(--_--background-color))` overlay sweeps across the
//! shape from `translateX(-100%)` to `translateX(100%)` in 1.2 s. Because the overlay uses the
//! same translucent colour as the shape itself, it double-composites into a soft sheen. The port
//! paints that alpha ramp strip-by-strip on a [`gpui::canvas`] and drives it with
//! [`gpui::Animation`], mirroring `loading::LoadingStripes`.
//!
//! # Deviations from the web component
//!
//! * `width`/`height` accept pixels only (Gravity also accepts CSS strings such as `"50%"`); the
//!   width defaults to `100%` like the web component.
//! * The `text` variant's `1em`/`1lh` sizes are resolved from the [`TextVariant`] passed to
//!   [`Skeleton::text_variant`] (default `body-1`, i.e. 13 px font in an 18 px line box), instead
//!   of inheriting the surrounding CSS `font-size`/`line-height`.
//! * `--g-skeleton-background-color` is exposed as [`Skeleton::background`].
//! * `prefers-reduced-motion` cannot be queried from GPUI; use [`SkeletonAnimation::None`] to
//!   render a static placeholder.
//! * `className`/`style`/`data-qa` DOM passthroughs have no GPUI equivalent.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, Bounds, ElementId, Hsla, IntoElement, Pixels, RenderOnce,
    SharedString, Styled, Window, canvas, div, fill, point, prelude::*, px, size,
};

use crate::theme::control_heights;
use crate::theme::{ActiveTheme, TextMetrics};
use crate::typography::TextVariant;

/// The animation applied to a [`Skeleton`], mirroring Gravity's `animation` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkeletonAnimation {
    /// A sheen sweeping left to right (Gravity's default).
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
    width: Option<Pixels>,
    height: Option<Pixels>,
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
        self.width = Some(width.into());
        self
    }

    /// The height in pixels; defaults to the `size` height.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// The typography the `text` variant measures `1em`/`1lh` from (default `body-1`).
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let background: Hsla = self
            .background
            .unwrap_or_else(|| theme.color.base_generic.into());
        let metrics: TextMetrics = self
            .text_variant
            .unwrap_or(TextVariant::Body1)
            .metrics(theme);
        let default_radius = self
            .size
            .map(|size| size.radius(theme))
            .unwrap_or(theme.radius.s);

        let mut height = self.height;
        let mut width = self.width;
        let mut margin_y = px(0.0);
        let mut radius = default_radius;

        match self.variant {
            SkeletonVariant::Rect => {
                if height.is_none() {
                    height = self.size.map(SkeletonSize::height);
                }
            }
            SkeletonVariant::Square | SkeletonVariant::Circle => {
                // `aspect-ratio: 1` with `width: auto`: the width follows the height.
                let h = height
                    .unwrap_or_else(|| self.size.map(SkeletonSize::height).unwrap_or(px(0.0)));
                height = Some(h);
                width = Some(width.unwrap_or(h));
                if self.variant == SkeletonVariant::Circle {
                    radius = h / 2.0;
                }
            }
            SkeletonVariant::Text => {
                // `height: 1em; margin-block: calc((1lh - 1em) / 2)`.
                height = Some(height.unwrap_or(metrics.font_size));
                margin_y = (metrics.line_height - metrics.font_size) / 2.0;
            }
        }

        // `g-skeleton`: inline-block, `width: 100%`, `overflow: hidden`, `border-radius`, the
        // token background and the variant height.
        let mut root = div()
            .relative()
            .overflow_hidden()
            .bg(background)
            .rounded(radius)
            .mt(margin_y)
            .mb(margin_y);

        root = match width {
            Some(width) => root.w(width),
            None => root.w_full(),
        };
        if let Some(height) = height {
            root = root.h(height);
        }

        match self.animation {
            SkeletonAnimation::None => root.into_any_element(),
            SkeletonAnimation::Pulse => {
                // `g-skeletonPulse`: opacity 100 % → 50 % → 100 %, 1.5 s, linear, infinite.
                let id = ElementId::Name(format!("{}-pulse", self.id).into());
                root.with_animation(
                    id,
                    Animation::new(Duration::from_millis(1500)).repeat(),
                    |root, delta| root.opacity(pulse_opacity(delta)),
                )
                .into_any_element()
            }
            SkeletonAnimation::Gradient => {
                let id = ElementId::Name(format!("{}-gradient", self.id).into());
                root.child(Shimmer::new(id, background).animated())
                    .into_any_element()
            }
        }
    }
}

/// The sweeping gradient overlay of the `gradient` animation.
#[derive(IntoElement)]
struct Shimmer {
    id: ElementId,
    color: Hsla,
    progress: f32,
}

impl Shimmer {
    fn new(id: ElementId, color: Hsla) -> Self {
        Self {
            id,
            color,
            progress: 0.0,
        }
    }

    fn animated(self) -> impl IntoElement {
        let id = self.id.clone();
        self.with_animation(
            id,
            // `g-skeleton`: translateX(-100%) → translateX(100%), 1.2 s ease-out, infinite.
            Animation::new(Duration::from_millis(1200))
                .repeat()
                .with_easing(ease_out),
            |shimmer, delta| shimmer.progress(delta),
        )
    }

    fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }
}

impl RenderOnce for Shimmer {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let progress = self.progress;
        let color = self.color;
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| paint_shimmer(bounds, color, progress, window),
        )
        .absolute()
        .inset_0()
    }
}

/// Paints the `linear-gradient(90deg, transparent, color)` overlay at its translated position.
///
/// CSS composites the overlay on top of the shape: its opaque end is exactly the shape colour, so
/// the shape gets a sheen whose alpha ramps from 0 to the shape colour's alpha across the moving
/// band. The band is drawn as 2 px vertical strips (a linear alpha ramp, no gradient primitive).
fn paint_shimmer(bounds: Bounds<Pixels>, color: Hsla, progress: f32, window: &mut Window) {
    let width = bounds.size.width;
    let height = bounds.size.height;
    if width <= px(0.0) || height <= px(0.0) {
        return;
    }
    // translateX(-100%) → translateX(100%).
    let shift = width * (-1.0 + 2.0 * progress.clamp(0.0, 1.0));
    let start = shift.max(px(0.0));
    let end = (shift + width).min(width);
    let strip = px(2.0);
    let mut x = start;
    while x < end {
        let strip_width = strip.min(end - x);
        let ramp = ((x - shift) / width).clamp(0.0, 1.0);
        let mut sheen = color;
        sheen.a *= ramp;
        if sheen.a > 0.0 {
            let strip_bounds = Bounds::new(
                point(bounds.origin.x + x, bounds.origin.y),
                size(strip_width, height),
            );
            window.paint_quad(fill(strip_bounds, sheen));
        }
        x = x + strip;
    }
}

/// `g-skeletonPulse`: opacity 1 → 0.5 at 50 % → 1, linear.
fn pulse_opacity(t: f32) -> f32 {
    let t = t.rem_euclid(1.0);
    1.0 - 0.5 * (1.0 - (2.0 * t - 1.0).abs())
}

/// Approximation of the CSS `ease-out` timing function (`cubic-bezier(0, 0, 0.58, 1)`).
fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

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
    fn pulse_is_symmetric() {
        assert!((pulse_opacity(0.0) - 1.0).abs() < f32::EPSILON);
        assert!((pulse_opacity(0.5) - 0.5).abs() < f32::EPSILON);
        assert!((pulse_opacity(1.0) - 1.0).abs() < f32::EPSILON);
    }
}
