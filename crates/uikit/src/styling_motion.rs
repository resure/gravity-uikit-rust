use std::time::{Duration, Instant};

use gpui::{Bounds, Hsla, Pixels, Rgba, point, size};

pub(crate) fn scale_from_center(bounds: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let width = bounds.size.width * scale;
    let height = bounds.size.height * scale;
    Bounds {
        origin: bounds.center() - point(width * 0.5, height * 0.5),
        size: size(width, height),
    }
}

#[derive(Default)]
pub(crate) struct ColorMotion(Option<(Hsla, Hsla, Instant)>);

impl ColorMotion {
    pub(crate) fn color(
        &mut self,
        target: Hsla,
        now: Instant,
        duration: Duration,
        animate: bool,
    ) -> (Hsla, bool) {
        self.color_eased(target, now, duration, animate, std::convert::identity)
    }

    pub(crate) fn color_eased(
        &mut self,
        target: Hsla,
        now: Instant,
        duration: Duration,
        animate: bool,
        ease: impl FnOnce(f32) -> f32,
    ) -> (Hsla, bool) {
        let (source, destination, start) = self.0.unwrap_or((target, target, now));
        let elapsed = now.saturating_duration_since(start);
        if !animate {
            self.0 = Some((target, target, now));
            return (target, false);
        }
        let mixed = if elapsed < duration {
            mix_color(
                source,
                destination,
                ease(elapsed.as_secs_f32() / duration.as_secs_f32()),
            )
        } else {
            destination
        };
        if destination != target {
            self.0 = Some((mixed, target, now));
            (mixed, mixed != target)
        } else {
            self.0.get_or_insert((target, target, now));
            (mixed, source != destination && elapsed < duration)
        }
    }
}

pub(crate) fn mix_color(from: Hsla, to: Hsla, progress: f32) -> Hsla {
    if from == to || progress <= 0.0 {
        return from;
    }
    if progress >= 1.0 {
        return to;
    }

    let from = Rgba::from(from);
    let to = Rgba::from(to);
    let from_weight = from.a * (1.0 - progress);
    let to_weight = to.a * progress;
    let alpha = from_weight + to_weight;
    if alpha == 0.0 {
        return Hsla::transparent_black();
    }
    let channel = |a, b| (a * from_weight + b * to_weight) / alpha;
    Rgba {
        r: channel(from.r, to.r),
        g: channel(from.g, to.g),
        b: channel(from.b, to.b),
        a: alpha,
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::overlay::OverlayEasing;

    #[test]
    fn label_color_timing_matches_gravity_at_quarter_frames() {
        let mut state = ColorMotion::default();
        let now = Instant::now();
        let duration = Duration::from_millis(150);
        let theme = crate::theme::Theme::light();
        let base = theme.color.base_misc_light.into();
        let hover = theme.color.base_misc_light_hover.into();
        let ease = |time| OverlayEasing::EaseInOut.at(time);

        state.color_eased(base, now, duration, true, ease);
        state.color_eased(hover, now, duration, true, ease);
        for (time, browser_alpha) in [(0.25, 0.17), (0.50, 0.225), (0.75, 0.281)] {
            let (picked, moving) =
                state.color_eased(hover, now + duration.mul_f32(time), duration, true, ease);
            assert!(moving);
            assert!((Rgba::from(picked).a - browser_alpha).abs() < 0.003);
        }
    }

    #[test]
    fn fades_transparent_colors_without_darkening_and_reverses_from_the_current_color() {
        let clear = Hsla::transparent_black();
        let color = gpui::hsla(0.0, 1.0, 0.5, 0.8);
        let duration = Duration::from_millis(150);
        let mut state = ColorMotion::default();
        let now = Instant::now();
        assert_eq!(state.color(clear, now, duration, true), (clear, false));
        assert_eq!(state.color(color, now, duration, true), (clear, true));

        let halfway_at = now + duration / 2;
        let (halfway, running) = state.color(color, halfway_at, duration, true);
        let halfway_rgba = Rgba::from(halfway);
        assert!(running);
        assert!((halfway_rgba.a - 0.4).abs() < 0.001);
        assert!((halfway_rgba.r - 1.0).abs() < 0.001);
        assert_eq!(
            state.color(clear, halfway_at, duration, true),
            (halfway, true)
        );
        assert_eq!(
            state.color(clear, halfway_at + duration, duration, true),
            (clear, false)
        );
        assert_eq!(
            state.color(color, halfway_at + duration, duration, false),
            (color, false)
        );
    }
}
