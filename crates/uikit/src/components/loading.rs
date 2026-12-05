//! Shared loading visuals.
//!
//! Gravity's loading state is a repeating diagonal stripe pattern (`@mixin loading` in
//! `styles/mixins.scss`): 4px of colour, 4px of transparency, at −45°, animated by shifting the
//! pattern. GPUI has no gradient fills, so the stripes are painted as parallelogram paths on a
//! [`gpui::canvas`] and animated with [`gpui::Animation`].
//!
//! [`Spinner`] is the rotating ring used by `Spin`/`Loader`/`Progress`.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, Bounds, ElementId, Hsla, IntoElement, PathBuilder, Pixels,
    RenderOnce, Styled, Window, canvas, point, px,
};

/// A Gravity loading indicator built from diagonal stripes.
#[derive(IntoElement)]
pub struct LoadingStripes {
    id: ElementId,
    base: Hsla,
    stripe: Hsla,
    progress: f32,
}

impl LoadingStripes {
    /// An absolutely positioned stripe overlay.
    ///
    /// `base` is painted over the whole area first (Gravity's first gradient stop, which equals
    /// the button background), then the stripes in [`LoadingStripes::stripe`] colour.
    pub fn new(base: impl Into<Hsla>) -> Self {
        let base = base.into();
        Self {
            id: ElementId::Name("gravity-loading-stripes".into()),
            base,
            stripe: base,
            progress: 0.0,
        }
    }

    /// The colour of the visible stripes (Gravity's second gradient stop, usually the hover
    /// background of the component).
    pub fn stripe(mut self, color: impl Into<Hsla>) -> Self {
        self.stripe = color.into();
        self
    }

    /// The id used for the animation state; defaults to a generic name.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The overlay with Gravity's 500ms repeating animation applied.
    pub fn animated(self) -> impl IntoElement {
        let id = self.id.clone();
        self.with_animation(
            id,
            Animation::new(Duration::from_millis(500)).repeat(),
            |this, delta| this.progress(delta),
        )
    }

    fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }
}

impl RenderOnce for LoadingStripes {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                paint_stripes(bounds, self.base, self.stripe, self.progress, window)
            },
        )
        .absolute()
        .inset_0()
        .overflow_hidden()
    }
}

fn paint_stripes(
    bounds: Bounds<Pixels>,
    base: Hsla,
    stripe_color: Hsla,
    progress: f32,
    window: &mut Window,
) {
    let width = bounds.size.width;
    let height = bounds.size.height;
    let origin = bounds.origin;
    window.paint_quad(gpui::fill(bounds, base));
    let period = px(STRIPE_PERIOD);
    let stripe = px(STRIPE_WIDTH);
    let offset = period * progress;
    // Stripes lean at 45° upwards to the right (CSS `repeating-linear-gradient(-45deg, …)`): a
    // stripe entering the top edge at x leaves the bottom edge at x - height. Clip every
    // parallelogram to the rect so nothing bleeds outside the element.
    let start = px(0.0) - period;
    let mut x = start + offset;
    while x < width + height + period {
        let top_left = (x, px(0.0));
        let top_right = (x + stripe, px(0.0));
        let bottom_right = (x + stripe - height, height);
        let bottom_left = (x - height, height);
        let clipped = clip_x(
            &[top_left, top_right, bottom_right, bottom_left],
            px(0.0),
            width,
        );
        if clipped.len() >= 3 {
            let mut path = PathBuilder::fill();
            path.move_to(point(origin.x + clipped[0].0, origin.y + clipped[0].1));
            for (px_x, px_y) in clipped.iter().skip(1) {
                path.line_to(point(origin.x + *px_x, origin.y + *px_y));
            }
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, stripe_color);
            }
        }
        x = x + period;
    }
}

/// Sutherland–Hodgman clipping of a polygon against `min <= x <= max`.
fn clip_x(points: &[(Pixels, Pixels)], min: Pixels, max: Pixels) -> Vec<(Pixels, Pixels)> {
    fn clip_edge(
        input: &[(Pixels, Pixels)],
        inside: impl Fn(Pixels) -> bool,
        boundary: Pixels,
    ) -> Vec<(Pixels, Pixels)> {
        let mut output = Vec::with_capacity(input.len() + 1);
        for index in 0..input.len() {
            let current = input[index];
            let previous = input[(index + input.len() - 1) % input.len()];
            let current_inside = inside(current.0);
            let previous_inside = inside(previous.0);
            if current_inside {
                if !previous_inside {
                    output.push(intersect_x(previous, current, boundary));
                }
                output.push(current);
            } else if previous_inside {
                output.push(intersect_x(previous, current, boundary));
            }
        }
        output
    }

    fn intersect_x(
        a: (Pixels, Pixels),
        b: (Pixels, Pixels),
        boundary: Pixels,
    ) -> (Pixels, Pixels) {
        let delta = b.0 - a.0;
        let t = if delta == px(0.0) {
            0.0
        } else {
            (boundary - a.0) / delta
        };
        let y = a.1 + (b.1 - a.1) * t;
        (boundary, y)
    }

    let points = clip_edge(points, |x| x >= min, min);
    clip_edge(&points, |x| x <= max, max)
}

/// Stripe geometry of Gravity's loading pattern.
const STRIPE_WIDTH: f32 = 4.0;
const STRIPE_PERIOD: f32 = 8.0;

/// A rotating ring — Gravity's `Spin`/`Loader` skin.
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    size: Pixels,
    color: Hsla,
    progress: f32,
}

impl Spinner {
    /// A spinner `size` px wide in `color`.
    pub fn new(size: impl Into<Pixels>, color: impl Into<Hsla>) -> Self {
        Self {
            id: ElementId::Name("gravity-spinner".into()),
            size: size.into(),
            color: color.into(),
            progress: 0.0,
        }
    }

    /// The id used for the animation state; defaults to a generic name.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The spinner with a one-second repeating rotation.
    pub fn animated(self) -> impl IntoElement {
        let id = self.id.clone();
        self.with_animation(
            id,
            Animation::new(Duration::from_millis(1000)).repeat(),
            |this, delta| this.progress(delta),
        )
    }

    fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| paint_spinner(bounds, self.color, self.progress, window),
        )
        .size(self.size)
    }
}

fn paint_spinner(bounds: Bounds<Pixels>, color: Hsla, progress: f32, window: &mut Window) {
    let size = bounds.size.width.min(bounds.size.height);
    let center = bounds.center();
    let radius = (size / 2.0) - px(1.0);
    let start_angle = progress * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
    // Gravity's Spin is a 3/4 ring; fade the tail so the rotation is visible.
    let sweep = std::f32::consts::TAU * 0.75;
    let segments = 40;
    let mut path = PathBuilder::stroke(if size > px(20.0) { px(1.5) } else { size * 0.08 });
    for index in 0..=segments {
        let t = index as f32 / segments as f32;
        let angle = start_angle + sweep * t;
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
