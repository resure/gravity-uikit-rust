use std::time::{Duration, Instant};

use gpui::Pixels;

#[derive(Clone, Copy)]
pub(super) struct PageScroll {
    from: Pixels,
    pub(super) target: Pixels,
    started: Instant,
    duration: Duration,
    initial_slope: f32,
}

impl PageScroll {
    pub(super) fn new(from: Pixels, target: Pixels, now: Instant, velocity: f32) -> Option<Self> {
        Self::with_duration(from, target, now, velocity, Duration::from_millis(150))
    }

    pub(super) fn track(from: Pixels, target: Pixels, now: Instant, velocity: f32) -> Option<Self> {
        // Chromium uses shorter rail animations as the scroll distance grows.
        let distance = f64::from(f32::from((target - from).abs()));
        let seconds = (0.2 - (distance - 120.0) / 3600.0).clamp(0.1, 0.2);
        Self::with_duration(
            from,
            target,
            now,
            velocity,
            Duration::from_secs_f64(seconds),
        )
    }

    fn with_duration(
        from: Pixels,
        target: Pixels,
        now: Instant,
        velocity: f32,
        mut duration: Duration,
    ) -> Option<Self> {
        let distance = f32::from(target - from);
        if distance.abs() < 0.01 {
            return None;
        }

        // Preserve the current velocity when a page animation changes destination.
        if (distance * velocity) > 0.0 {
            let seconds = 2.5 * f64::from(distance) / f64::from(velocity);
            if seconds < duration.as_secs_f64() {
                duration = Duration::from_secs_f64(seconds);
            }
        }
        Some(Self {
            from,
            target,
            started: now,
            duration,
            initial_slope: (velocity * duration.as_secs_f32() / distance).clamp(-1000.0, 1000.0),
        })
    }

    pub(super) fn sample(self, now: Instant) -> (Pixels, f32, bool) {
        let elapsed = now.saturating_duration_since(self.started);
        if elapsed >= self.duration {
            return (self.target, 0.0, false);
        }
        let progress = elapsed.as_secs_f32() / self.duration.as_secs_f32();
        const X1: f32 = 0.42;
        const X2: f32 = 0.58;
        let bezier = |t: f32, p1, p2| {
            let rest = 1.0 - t;
            3.0 * rest * t * (rest * p1 + t * p2) + t * t * t
        };
        let derivative = |t: f32, p1, p2| {
            let rest = 1.0 - t;
            3.0 * (rest * rest * p1 + 2.0 * rest * t * (p2 - p1) + t * t * (1.0 - p2))
        };
        let mut parameter = 0.0;
        if progress > 0.0 {
            let (mut lower, mut upper) = (0.0, 1.0);
            for _ in 0..14 {
                let midpoint = (lower + upper) * 0.5;
                if bezier(midpoint, X1, X2) < progress {
                    lower = midpoint;
                } else {
                    upper = midpoint;
                }
            }
            parameter = (lower + upper) * 0.5;
        }
        let y1 = X1 * self.initial_slope;
        let distance = self.target - self.from;
        let offset = self.from + distance * bezier(parameter, y1, 1.0);
        let velocity = f32::from(distance) * derivative(parameter, y1, 1.0)
            / (derivative(parameter, X1, X2) * self.duration.as_secs_f32());
        (offset, velocity, true)
    }

    pub(super) fn translate(&mut self, offset: Pixels) {
        self.from += offset;
        self.target += offset;
    }
}
