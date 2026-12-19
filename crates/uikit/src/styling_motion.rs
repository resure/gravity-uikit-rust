use std::time::{Duration, Instant};

use gpui::{Bounds, Hsla, ParentElement, Pixels, Rgba, Styled, Window, canvas, point, size};

pub(crate) fn request_visible_frame(bounds: Bounds<Pixels>, window: &mut Window) {
    if bounds.size.width > Pixels::ZERO
        && bounds.size.height > Pixels::ZERO
        && bounds.intersects(&window.content_mask().bounds)
    {
        window.request_animation_frame();
    }
}

pub fn animate_visible<T: ParentElement>(element: T) -> T {
    element.child(
        canvas(
            |bounds, window, _| request_visible_frame(bounds, window),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0(),
    )
}

pub(crate) fn scale_from_center(bounds: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let width = bounds.size.width * scale;
    let height = bounds.size.height * scale;
    Bounds {
        origin: bounds.center() - point(width * 0.5, height * 0.5),
        size: size(width, height),
    }
}

pub(crate) struct Tween<T>(Option<Transition<T>>);

#[derive(Clone, Copy)]
struct Transition<T> {
    from: T,
    to: T,
    reversing_start: T,
    start: Instant,
    shortening: f32,
}

impl<T> Default for Tween<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T: Copy + PartialEq> Tween<T> {
    pub(crate) fn sample_eased(
        &mut self,
        target: T,
        now: Instant,
        duration: Duration,
        animate: bool,
        ease: impl FnOnce(f32) -> f32,
        mix: impl Fn(T, T, f32) -> T,
    ) -> (T, bool) {
        let Some(previous) = self.0.filter(|_| animate && !duration.is_zero()) else {
            self.0 = Some(Transition {
                from: target,
                to: target,
                reversing_start: target,
                start: now,
                shortening: 1.0,
            });
            return (target, false);
        };
        let elapsed = now.saturating_duration_since(previous.start);
        if previous.from == previous.to && previous.to == target {
            return (target, false);
        }
        let duration = if previous.shortening == 1.0 {
            duration
        } else {
            duration.mul_f64(previous.shortening.into())
        };
        let moving = elapsed < duration && previous.from != previous.to;
        let progress = if moving {
            ease(elapsed.as_secs_f32() / duration.as_secs_f32())
        } else {
            1.0
        };
        let current = if moving {
            mix(previous.from, previous.to, progress)
        } else {
            previous.to
        };
        if target == previous.to {
            return (current, moving);
        }
        let reversing = moving && target == previous.reversing_start;
        self.0 = Some(Transition {
            from: current,
            to: target,
            reversing_start: if reversing { previous.to } else { current },
            start: now,
            shortening: if reversing {
                (1.0 - previous.shortening * (1.0 - progress)).clamp(0.0, 1.0)
            } else {
                1.0
            },
        });
        (current, current != target)
    }
}

pub(crate) type ColorMotion = Tween<Hsla>;

impl Tween<Hsla> {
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
        self.sample_eased(target, now, duration, animate, ease, mix_color)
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

    #[gpui::test]
    fn clipped_controls_only_request_frames_when_visible(cx: &mut gpui::TestAppContext) {
        use gpui::{Window, div, prelude::*, px};
        struct Page(gpui::ScrollHandle, bool);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .id("page")
                    .h(px(80.))
                    .overflow_y_scroll()
                    .track_scroll(&self.0)
                    .child(
                        div()
                            .pl(px(40.))
                            .h(px(400.))
                            .flex()
                            .items_start()
                            .child(crate::Checkbox::new("check").checked(self.1))
                            .child(crate::Radio::new("radio").checked(self.1))
                            .child(
                                crate::Button::new("button")
                                    .label("Toggle")
                                    .selected(self.1),
                            ),
                    )
            }
        }
        cx.update(crate::init);
        let scroll = gpui::ScrollHandle::new();
        let (page, cx) = cx.add_window_view(|_, _| Page(scroll.clone(), false));
        cx.run_until_parked();
        cx.update(|window, cx| window.simulate_next_frame(cx));
        for (offset, visible) in [(-180., false), (0., true)] {
            scroll.set_offset(point(px(0.), px(offset)));
            cx.update(|_, cx| {
                page.update(cx, |page, cx| {
                    page.1 = !page.1;
                    cx.notify();
                })
            });
            cx.run_until_parked();
            let frames = cx.update(|window, cx| window.simulate_next_frame(cx));
            assert_eq!(frames > 0, visible, "{frames} callbacks at {offset}");
            cx.executor().advance_clock(Duration::from_millis(50));
        }
    }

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
    fn repeated_hover_reversals_preserve_linear_speed() {
        let mut motion = ColorMotion::default();
        let off = Hsla::transparent_black();
        let on = gpui::hsla(0., 1., 0.5, 1.);
        let start = Instant::now();
        let mut sample = |target, ms| {
            motion.color(
                target,
                start + Duration::from_millis(ms),
                Duration::from_millis(150),
                true,
            )
        };
        sample(off, 0);
        sample(on, 0);
        assert!((sample(off, 60).0.a - 0.4).abs() < 0.001);
        assert!((sample(on, 90).0.a - 0.2).abs() < 0.001);
        assert!(sample(on, 209).1);
        assert_eq!(sample(on, 211), (on, false));
    }

    #[test]
    fn eased_hover_uses_distance_travelled_for_the_return_duration() {
        let mut motion = ColorMotion::default();
        let off = Hsla::transparent_black();
        let on = gpui::hsla(0., 1., 0.5, 1.);
        let start = Instant::now();
        let duration = Duration::from_millis(150);
        let mut sample = |target, ms| {
            motion.color_eased(
                target,
                start + Duration::from_millis(ms),
                duration,
                true,
                |t| OverlayEasing::EaseInOut.at(t),
            )
        };
        sample(off, 0);
        sample(on, 0);
        let (color, _) = sample(off, 30);
        assert!((color.a - 0.082).abs() < 0.001);
        assert!(sample(off, 42).1);
        assert_eq!(sample(off, 43), (off, false));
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
            state.color(clear, halfway_at + duration / 2, duration, true),
            (clear, false)
        );
        assert_eq!(
            state.color(color, halfway_at + duration, duration, false),
            (color, false)
        );
    }
}
