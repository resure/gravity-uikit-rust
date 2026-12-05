//! Gravity [`Loader`] — the three-bar pulsing loading indicator.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `Loader/` (`Loader.tsx` + `Loader.scss`). Gravity's
//! Loader is three brand-coloured vertical bars that pulse out of phase: the outer bars are
//! `height / 1.5` tall while the centre bar is full height, with a `height / 4` gap between
//! them. All three share the `pulse` keyframes (opacity 100 % → 15 % → 100 %, 800 ms, infinite)
//! with 200/400/600 ms delays.
//!
//! Sizes (`$base-height-*`): `s` 20, `m` 28, `l` 36 px (default `s`).
//!
//! # Deviations from the web component
//!
//! * CSS keyframes with per-bar delays are expressed as three independent
//!   [`gpui::Animation`]s with a phase offset; the CSS `ease` timing function is approximated
//!   with a cubic smoothstep.
//! * `prefers-reduced-motion` cannot be queried from GPUI; the animation always runs (apps can
//!   render a static [`crate::Progress`] instead).
//! * The task description suggested a "centered spinner with optional text/overlay", but the
//!   actual Gravity 8.3.0 `Loader` is this three-bar indicator — the port mirrors the real
//!   component (and its SCSS) rather than that description.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, px,
};

use crate::theme::ActiveTheme;

/// The size of a [`Loader`], mirroring Gravity's `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LoaderSize {
    /// `$base-height-s`: 20 px. The default.
    #[default]
    S,
    /// `$base-height-m`: 28 px.
    M,
    /// `$base-height-l`: 36 px.
    L,
}

impl LoaderSize {
    /// All sizes, smallest first.
    pub const ALL: [Self; 3] = [Self::S, Self::M, Self::L];

    /// The Gravity CSS modifier name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
        }
    }

    /// The height of the centre bar (`$base-height-*`).
    fn base_height(self) -> Pixels {
        match self {
            Self::S => px(20.0),
            Self::M => px(28.0),
            Self::L => px(36.0),
        }
    }
}

/// The animation length of one pulse cycle (`$pulse-duration: 800ms`).
const PULSE_DURATION_MS: u64 = 800;
/// The keyframe opacity (`50% { opacity: 15% }`).
const PULSE_MIN_OPACITY: f32 = 0.15;

/// A three-bar pulsing loading indicator.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Loader, LoaderSize};
/// # fn build() -> impl gpui::IntoElement {
/// Loader::new("page-loading").size(LoaderSize::M)
/// # }
/// ```
#[derive(IntoElement)]
pub struct Loader {
    id: SharedString,
    size: LoaderSize,
}

impl Loader {
    /// A loader with a stable `id` (used for the per-bar animation state keys).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: LoaderSize::S,
        }
    }

    /// The loader size (Gravity `size`, default `s`).
    pub fn size(mut self, size: LoaderSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Loader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color: Hsla = cx.theme().color.base_brand.into();
        let height = self.size.base_height();
        let bar_width = height * 0.25;
        let side_height = height / 1.5;
        let id = self.id;

        // `g-loader`: inline-flex, align-items: center; bars are brand-coloured and animated
        // with 0/200/400/600 ms delays.
        div()
            .flex()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .child(
                LoaderBar::new(
                    ElementId::Name(format!("{id}-left").into()),
                    bar_width,
                    side_height,
                    px(0.0),
                    color,
                )
                .phase(0.75)
                .animated(),
            )
            .child(
                LoaderBar::new(
                    ElementId::Name(format!("{id}-center").into()),
                    bar_width,
                    height,
                    bar_width,
                    color,
                )
                .phase(0.5)
                .animated(),
            )
            .child(
                LoaderBar::new(
                    ElementId::Name(format!("{id}-right").into()),
                    bar_width,
                    side_height,
                    bar_width,
                    color,
                )
                .phase(0.25)
                .animated(),
            )
    }
}

/// One of the three pulsing bars.
#[derive(IntoElement)]
struct LoaderBar {
    id: ElementId,
    width: Pixels,
    height: Pixels,
    margin_left: Pixels,
    color: Hsla,
    /// Phase offset of the pulse, in turns (`delay / duration`).
    phase: f32,
    progress: f32,
}

impl LoaderBar {
    fn new(id: ElementId, width: Pixels, height: Pixels, margin_left: Pixels, color: Hsla) -> Self {
        Self {
            id,
            width,
            height,
            margin_left,
            color,
            phase: 0.0,
            progress: 0.0,
        }
    }

    fn phase(mut self, phase: f32) -> Self {
        self.phase = phase;
        self
    }

    fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }

    fn animated(self) -> impl IntoElement {
        let id = self.id.clone();
        self.with_animation(
            id,
            Animation::new(Duration::from_millis(PULSE_DURATION_MS)).repeat(),
            |bar, delta| bar.progress(delta),
        )
    }
}

impl RenderOnce for LoaderBar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let t = (self.progress + self.phase).rem_euclid(1.0);
        div()
            .w(self.width)
            .h(self.height)
            .ml(self.margin_left)
            .flex_shrink_0()
            .bg(self.color)
            .opacity(pulse_opacity(t))
    }
}

/// The opacity of a bar at cycle position `t` in `[0, 1)`.
///
/// CSS `@keyframes gpulse { 50% { opacity: 15% } }` with `ease` timing per keyframe segment.
fn pulse_opacity(t: f32) -> f32 {
    let t = t.rem_euclid(1.0);
    if t < 0.5 {
        1.0 + (PULSE_MIN_OPACITY - 1.0) * ease(t * 2.0)
    } else {
        PULSE_MIN_OPACITY + (1.0 - PULSE_MIN_OPACITY) * ease((t - 0.5) * 2.0)
    }
}

/// Approximation of the CSS `ease` timing function (cubic-bezier(0.25, 0.1, 0.25, 1)).
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_gravity() {
        assert_eq!(LoaderSize::S.base_height(), px(20.0));
        assert_eq!(LoaderSize::M.base_height(), px(28.0));
        assert_eq!(LoaderSize::L.base_height(), px(36.0));
        assert_eq!(LoaderSize::default(), LoaderSize::S);
        assert_eq!(LoaderSize::M.name(), "m");
        assert_eq!(LoaderSize::ALL.len(), 3);
    }

    #[test]
    fn pulse_bounces_between_full_and_min_opacity() {
        assert!((pulse_opacity(0.0) - 1.0).abs() < f32::EPSILON);
        assert!((pulse_opacity(0.5) - PULSE_MIN_OPACITY).abs() < f32::EPSILON);
        assert!((pulse_opacity(1.0) - 1.0).abs() < f32::EPSILON);
        // Wrapping is seamless.
        assert!((pulse_opacity(0.25) - pulse_opacity(1.25)).abs() < f32::EPSILON);
        assert!((0.0..=1.0).contains(&pulse_opacity(0.17)));
    }
}
