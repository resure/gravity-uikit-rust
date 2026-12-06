//! Gravity [`Spin`] — the rotating ring loading indicator.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `Spin/` (`Spin.tsx` + `Spin.scss`). Gravity draws the
//! ring with pure CSS: a `size`×`size` box is rotated by a 1 s linear infinite animation and
//! contains a right-half element with a 2 px brand-coloured border, no left border and fully
//! rounded right corners — i.e. a 180° ring arc of 2 px thickness. [`Spin`] paints that
//! arc on a [`gpui::canvas`], mirrored for right-to-left layouts.
//!
//! Sizes (`g-spin_size_*`): `xs` 16, `s` 24, `m` 28, `l` 32, `xl` 36 px. The ring colour is
//! `--g-spin-color`, defaulting to `--g-color-base-brand`; the `color` builder is the Rust
//! equivalent of that CSS variable.
//!
//! # Deviations from the web component
//!
//! * The `loading::Spinner` helper shared with `Loader`/`Button` paints a 3/4 ring with a
//!   size-dependent stroke and a spinner-specific geometry, so it cannot represent Gravity's
//!   Spin skin (a 2 px half-ring). The exact arc is drawn locally instead; `loading.rs` is
//!   untouched.
//! * `style`/`className`/`data-qa` DOM passthroughs have no GPUI equivalent.

use std::time::Instant;

use gpui::{
    App, ElementId, Hsla, IntoElement, PathBuilder, Pixels, RenderOnce, SharedString, Styled,
    Window, canvas, point, px,
};

use crate::theme::ActiveTheme;

/// The size of a [`Spin`], mirroring Gravity's `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpinSize {
    /// 16×16 px.
    Xs,
    /// 24×24 px.
    S,
    /// 28×28 px. The default.
    #[default]
    M,
    /// 32×32 px.
    L,
    /// 36×36 px.
    Xl,
}

impl SpinSize {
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

    /// The spinner's outer diameter in pixels.
    pub fn size(self) -> Pixels {
        match self {
            Self::Xs => px(16.0),
            Self::S => px(24.0),
            Self::M => px(28.0),
            Self::L => px(32.0),
            Self::Xl => px(36.0),
        }
    }
}

/// Gravity's ring thickness: `border: 2px solid` in `Spin.scss`.
const RING_STROKE: f32 = 2.0;

/// A rotating loading ring.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Spin, SpinSize};
/// # fn build() -> impl gpui::IntoElement {
/// Spin::new("saving-spinner").size(SpinSize::S)
/// # }
/// ```
#[derive(IntoElement)]
pub struct Spin {
    id: SharedString,
    size: SpinSize,
    color: Option<Hsla>,
    rtl: Option<bool>,
}

impl Spin {
    /// A spinner with a stable `id` (used for the animation state key).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: SpinSize::M,
            color: None,
            rtl: None,
        }
    }

    /// The spinner size (Gravity `size`, default `m`).
    pub fn size(mut self, size: SpinSize) -> Self {
        self.size = size;
        self
    }

    /// Overrides the ring colour. Gravity exposes this as the `--g-spin-color` CSS variable;
    /// the default is `base-brand`.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Start on the left half of the ring, as in a right-to-left Gravity layout.
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = Some(rtl);
        self
    }
}

impl RenderOnce for Spin {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = self
            .rtl
            .unwrap_or_else(|| crate::theme::direction(cx).is_rtl());
        let color = self
            .color
            .unwrap_or_else(|| cx.theme().color.base_brand.into());
        let start = (!crate::prefers_reduced_motion(cx)).then(|| {
            *window
                .use_keyed_state(ElementId::Name(self.id), cx, |_, _| Instant::now())
                .read(cx)
        });
        let size = self.size.size();
        canvas(
            move |bounds, window, _| {
                let visible = bounds.intersects(&window.content_mask().bounds);
                if visible && start.is_some() {
                    window.request_animation_frame();
                }
                visible
            },
            move |bounds, visible, window, _| {
                if visible {
                    let progress = start.map_or(0.0, |start| start.elapsed().as_secs_f32().fract());
                    paint_ring(bounds, size, color, progress, rtl, window);
                }
            },
        )
        .size(size)
    }
}

fn paint_ring(
    bounds: gpui::Bounds<Pixels>,
    size: Pixels,
    color: Hsla,
    progress: f32,
    rtl: bool,
    window: &mut Window,
) {
    let diameter = size.min(bounds.size.width).min(bounds.size.height);
    let center = bounds.center();
    let radius = diameter / 2.0 - px(RING_STROKE / 2.0);
    let rotation = progress * std::f32::consts::TAU;
    let start = rotation
        + if rtl {
            std::f32::consts::FRAC_PI_2
        } else {
            -std::f32::consts::FRAC_PI_2
        };
    let sweep = std::f32::consts::PI;
    let segments = 48;
    let mut path = PathBuilder::stroke(px(RING_STROKE));
    for index in 0..=segments {
        let t = index as f32 / segments as f32;
        let angle = start + sweep * t;
        let point = point(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        );
        if index == 0 {
            path.move_to(point);
        } else {
            path.line_to(point);
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_gravity() {
        assert_eq!(SpinSize::Xs.size(), px(16.0));
        assert_eq!(SpinSize::S.size(), px(24.0));
        assert_eq!(SpinSize::M.size(), px(28.0));
        assert_eq!(SpinSize::L.size(), px(32.0));
        assert_eq!(SpinSize::Xl.size(), px(36.0));
        assert_eq!(SpinSize::ALL.len(), 5);
        assert_eq!(SpinSize::M.name(), "m");
        assert_eq!(SpinSize::default(), SpinSize::M);
    }
}
