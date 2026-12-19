//! Shared loading visuals.
//!
//! Gravity's loading state is a repeating diagonal stripe pattern (`@mixin loading` in
//! `styles/mixins.scss`): two 4px bands at −45°, animated by shifting the pattern. The
//! stripes are painted on a [`gpui::canvas`].
//!
//! [`Spinner`] is the rotating ring used by `Spin`/`Loader`/`Progress`.

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    App, Bounds, ContentMask, Edges, ElementId, Hsla, IntoElement, PathBuilder, Pixels, RenderOnce,
    Styled, Window, canvas, point, px, size,
};

use crate::styling::CornerRadii;

use super::rounded_face::{fitted_corners, offset_corners, rounded_outline};

#[derive(Clone, Copy)]
struct RoundedStripes {
    corners: CornerRadii,
    layout_border: Edges<Pixels>,
    paint_border: Edges<Pixels>,
}

enum StripeClip {
    Rectangular,
    Rounded(RoundedStripes),
    Track {
        bounds: Rc<Cell<Bounds<Pixels>>>,
        radius: Pixels,
        translated_rtl: Option<bool>,
    },
}

/// A Gravity loading indicator built from diagonal stripes.
#[derive(IntoElement)]
pub struct LoadingStripes {
    id: ElementId,
    base: Hsla,
    stripe: Hsla,
    animated: bool,
    clip: StripeClip,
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
            animated: false,
            clip: StripeClip::Rectangular,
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

    pub(super) fn rounded(
        mut self,
        corners: CornerRadii,
        layout_border: Edges<Pixels>,
        paint_border: Edges<Pixels>,
    ) -> Self {
        self.clip = StripeClip::Rounded(RoundedStripes {
            corners,
            layout_border,
            paint_border,
        });
        self
    }

    pub(super) fn track_clip(
        mut self,
        bounds: Rc<Cell<Bounds<Pixels>>>,
        radius: Pixels,
        translated_rtl: Option<bool>,
    ) -> Self {
        self.clip = StripeClip::Track {
            bounds,
            radius,
            translated_rtl,
        };
        self
    }

    /// The overlay with Gravity's 500ms repeating animation applied.
    pub fn animated(mut self) -> impl IntoElement {
        self.animated = true;
        self
    }
}

impl RenderOnce for LoadingStripes {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let start = (self.animated && !crate::prefers_reduced_motion(cx))
            .then(|| animation_start(self.id.clone(), window, cx));
        let outset = match &self.clip {
            StripeClip::Rounded(rounded) => rounded.layout_border,
            _ => Edges::default(),
        };
        canvas(
            move |bounds, window, cx| visible_phase(bounds, window, cx, start, 500),
            move |bounds, phase, window, _| {
                let Some(phase) = phase else { return };
                let translation = if start.is_some() {
                    px(-12.0 * (1.0 - phase))
                } else {
                    Pixels::ZERO
                };
                match &self.clip {
                    StripeClip::Rounded(rounded) => {
                        paint_rounded_stripes(
                            bounds,
                            *rounded,
                            [self.base, self.stripe],
                            translation,
                            window,
                        );
                    }
                    StripeClip::Track {
                        bounds: track,
                        radius,
                        translated_rtl,
                    } => {
                        let track = track.get();
                        let mut pattern = bounds;
                        if let Some(rtl) = translated_rtl {
                            pattern.size.width = track.size.width;
                            if !rtl {
                                pattern.origin.x = bounds.right() - track.size.width;
                            }
                        }
                        let corners = fitted_corners(track, CornerRadii::all(*radius));
                        window.with_content_mask(Some(ContentMask { bounds }), |window| {
                            paint_clipped_stripes(
                                track,
                                corners,
                                pattern,
                                [self.base, self.stripe],
                                translation,
                                window,
                            );
                        });
                    }
                    StripeClip::Rectangular => {
                        paint_stripes(bounds, self.base, self.stripe, translation, window);
                    }
                }
            },
        )
        .absolute()
        .top(-outset.top)
        .bottom(-outset.bottom)
        .left(-outset.left)
        .right(-outset.right)
        .overflow_hidden()
    }
}

pub(super) fn animation_start(id: ElementId, window: &mut Window, cx: &mut App) -> Instant {
    *window
        .use_keyed_state(id, cx, |_, cx| cx.background_executor().now())
        .read(cx)
}

pub(super) fn cycle_phase(elapsed: Duration, period_ms: u64) -> f32 {
    let period = Duration::from_millis(period_ms).as_nanos();
    (elapsed.as_nanos() % period) as f32 / period as f32
}

pub(super) fn visible_phase(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &App,
    start: Option<Instant>,
    period_ms: u64,
) -> Option<f32> {
    visible_elapsed(bounds, window, cx, start).map(|elapsed| cycle_phase(elapsed, period_ms))
}

pub(super) fn visible_elapsed(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &App,
    start: Option<Instant>,
) -> Option<Duration> {
    (bounds.size.width > Pixels::ZERO
        && bounds.size.height > Pixels::ZERO
        && bounds.intersects(&window.content_mask().bounds))
    .then(|| {
        start.map_or(Duration::ZERO, |start| {
            window.request_animation_frame();
            cx.background_executor()
                .now()
                .saturating_duration_since(start)
        })
    })
}

fn paint_rounded_stripes(
    outer: Bounds<Pixels>,
    rounded: RoundedStripes,
    colors: [Hsla; 2],
    translation: Pixels,
    window: &mut Window,
) {
    let border = rounded.paint_border;
    let width = outer.size.width - border.left - border.right;
    let height = outer.size.height - border.top - border.bottom;
    if width <= Pixels::ZERO || height <= Pixels::ZERO {
        return;
    }

    let origin = outer.origin + point(border.left, border.top);
    let bounds = Bounds::new(origin, size(width, height));
    let corners = offset_corners(fitted_corners(outer, rounded.corners), 1.0, -border.top);
    paint_clipped_stripes(bounds, corners, bounds, colors, translation, window);
}

fn paint_clipped_stripes(
    bounds: Bounds<Pixels>,
    corners: CornerRadii,
    pattern: Bounds<Pixels>,
    colors: [Hsla; 2],
    translation: Pixels,
    window: &mut Window,
) {
    let origin = pattern.origin;
    let outline = rounded_outline(bounds, corners);
    // For a 45° band, x + y is constant along each edge.
    let projected: Vec<_> = outline
        .iter()
        .map(|point| {
            let point = *point - origin;
            (point.x + point.y, point.y)
        })
        .collect();
    let stripe = px(4.0 * std::f32::consts::SQRT_2);
    let period = stripe * 2.0;
    let (start, end) = stripe_range(pattern.size.width, pattern.size.height, stripe, translation);
    for (offset, color) in [(Pixels::ZERO, colors[1]), (stripe, colors[0])] {
        if color.a <= 0.0 {
            continue;
        }
        let mut path = PathBuilder::fill();
        let mut x = start + offset;
        while x < end {
            let band = clip_x(&projected, x, x + stripe);
            if let [first, rest @ ..] = band.as_slice()
                && rest.len() >= 2
            {
                path.move_to(origin + point(first.0 - first.1, first.1));
                for &(projected_x, y) in rest {
                    path.line_to(origin + point(projected_x - y, y));
                }
                path.close();
            }
            x += period;
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}

fn stripe_range(
    width: Pixels,
    height: Pixels,
    stripe: Pixels,
    translation: Pixels,
) -> (Pixels, Pixels) {
    let period = stripe * 2.0;
    let phase = f32::from(width * 1.5 + height - stripe + translation);
    (
        px(phase.rem_euclid(f32::from(period))) - period,
        width + height + period,
    )
}

fn paint_stripes(
    bounds: Bounds<Pixels>,
    base: Hsla,
    stripe_color: Hsla,
    translation: Pixels,
    window: &mut Window,
) {
    let width = bounds.size.width;
    let height = bounds.size.height;
    window.paint_quad(gpui::fill(bounds, base));
    let stripe = px(4.0 * std::f32::consts::SQRT_2);
    let period = stripe * 2.0;
    // Stripes lean at 45° upwards to the right (CSS `repeating-linear-gradient(-45deg, …)`): a
    // stripe entering the top edge at x leaves the bottom edge at x - height. Clip every
    // parallelogram to the rect so nothing bleeds outside the element.
    let (mut x, end) = stripe_range(width, height, stripe, translation);
    while x < end {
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
            path.move_to(point(
                bounds.origin.x + clipped[0].0,
                bounds.origin.y + clipped[0].1,
            ));
            for (px_x, px_y) in clipped.iter().skip(1) {
                path.line_to(point(bounds.origin.x + *px_x, bounds.origin.y + *px_y));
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

    fn intersect_x(a: (Pixels, Pixels), b: (Pixels, Pixels), boundary: Pixels) -> (Pixels, Pixels) {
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

/// A rotating ring — Gravity's `Spin`/`Loader` skin.
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    size: Pixels,
    color: Hsla,
    animated: bool,
}

impl Spinner {
    /// A spinner `size` px wide in `color`.
    pub fn new(size: impl Into<Pixels>, color: impl Into<Hsla>) -> Self {
        Self {
            id: ElementId::Name("gravity-spinner".into()),
            size: size.into(),
            color: color.into(),
            animated: false,
        }
    }

    /// The id used for the animation state; defaults to a generic name.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The spinner with a one-second repeating rotation.
    pub fn animated(mut self) -> impl IntoElement {
        self.animated = true;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let start = (self.animated && !crate::prefers_reduced_motion(cx))
            .then(|| animation_start(self.id, window, cx));
        canvas(
            move |bounds, window, cx| visible_phase(bounds, window, cx, start, 1000),
            move |bounds, phase, window, _| {
                if let Some(phase) = phase {
                    paint_spinner(bounds, self.color, phase, window);
                }
            },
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
    let mut path = PathBuilder::stroke(if size > px(20.0) {
        px(1.5)
    } else {
        size * 0.08
    });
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

#[cfg(test)]
#[gpui::test]
fn loading_effects_stop_and_resume_with_motion_preference(cx: &mut gpui::TestAppContext) {
    use crate::{
        Label, Loader, MotionPreference, Skeleton, SkeletonAnimation, set_motion_preference,
    };
    use gpui::{div, prelude::*};
    struct Indicators;
    impl gpui::Render for Indicators {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .child(Loader::new("loader"))
                .child(Label::new("label").loading(true))
                .child(
                    Skeleton::new("pulse")
                        .animation(SkeletonAnimation::Pulse)
                        .width(px(80.)),
                )
                .child(Spinner::new(px(16.), gpui::black()).animated())
                .child(
                    div()
                        .relative()
                        .size(px(30.))
                        .child(LoadingStripes::new(gpui::black()).animated()),
                )
        }
    }
    cx.update(|cx| {
        crate::init(cx);
        set_motion_preference(cx, MotionPreference::Full);
    });
    let (_, cx) = cx.add_window_view(|_, _| Indicators);
    let frame = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, cx| window.simulate_next_frame(cx))
    };
    assert!(frame(cx) > 0);
    cx.update(|_, cx| set_motion_preference(cx, MotionPreference::Reduced));
    frame(cx);
    assert_eq!(frame(cx), 0);
    cx.update(|_, cx| set_motion_preference(cx, MotionPreference::Full));
    assert!(frame(cx) > 0);
}
