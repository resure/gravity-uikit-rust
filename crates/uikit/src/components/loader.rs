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
use std::time::Instant;

use gpui::{
    App, Bounds, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window,
    canvas, fill, point, px, size,
};

use crate::components::overlay::OverlayEasing;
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
const PULSE_DURATION: f32 = 0.8;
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
    rtl: Option<bool>,
}

impl Loader {
    /// A loader with a stable `id` (used for the per-bar animation state keys).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: LoaderSize::S,
            rtl: None,
        }
    }

    /// The loader size (Gravity `size`, default `s`).
    pub fn size(mut self, size: LoaderSize) -> Self {
        self.size = size;
        self
    }

    /// Start the staggered pulse from the right, as in a right-to-left Gravity layout.
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = Some(rtl);
        self
    }
}

impl RenderOnce for Loader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = self
            .rtl
            .unwrap_or_else(|| crate::theme::direction(cx).is_rtl());
        let id = ElementId::Name(self.id);
        let start = window.use_keyed_state(id, cx, |_, _| Instant::now());
        let start = *start.read(cx);
        let color: Hsla = cx.theme().color.base_brand.into();
        let height = self.size.base_height();
        let bar_width = height * 0.25;
        let side_height = height / 1.5;
        canvas(
            |bounds, window, _| {
                let visible = bounds.intersects(&window.content_mask().bounds);
                if visible {
                    window.request_animation_frame();
                }
                visible
            },
            move |bounds, visible, window, _| {
                if !visible {
                    return;
                }
                let elapsed = start.elapsed().as_secs_f32();
                for (index, (bar_height, delay)) in
                    [(side_height, 0.2), (height, 0.4), (side_height, 0.6)]
                        .into_iter()
                        .enumerate()
                {
                    let offset = if rtl { 2 - index } else { index };
                    let bar = Bounds::new(
                        point(
                            bounds.origin.x + bar_width * (2 * offset) as f32,
                            bounds.origin.y + (height - bar_height) / 2.0,
                        ),
                        size(bar_width, bar_height),
                    );
                    let opacity = pulse_opacity((elapsed - delay).max(0.0) / PULSE_DURATION);
                    window.paint_quad(fill(bar, color.opacity(opacity)));
                }
            },
        )
        .w(bar_width * 5.0)
        .h(height)
        .flex_shrink_0()
    }
}

fn pulse_opacity(t: f32) -> f32 {
    let t = t.rem_euclid(1.0);
    if t < 0.5 {
        1.0 + (PULSE_MIN_OPACITY - 1.0) * OverlayEasing::Ease.at(t * 2.0)
    } else {
        PULSE_MIN_OPACITY + (1.0 - PULSE_MIN_OPACITY) * OverlayEasing::Ease.at((t - 0.5) * 2.0)
    }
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
