//! Gravity [`ArrowToggle`] — the animated chevron used by expandable controls.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `ArrowToggle/` (`ArrowToggle.tsx` +
//! `ArrowToggle.scss`): a `size`×`size` chevron that points in one of four directions.
//!
//! Use [`ArrowToggle::id`] to animate a chevron across direction changes. Use
//! [`crate::styling::h_flex`] to place the chevron inline with a label.

use std::{
    f32::consts::{FRAC_PI_2, PI, TAU},
    time::{Duration, Instant},
};

use gpui::{
    App, Bounds, Canvas, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Styled,
    TransformationMatrix, Window, canvas, px, radians,
};

use crate::{
    components::overlay::{OverlayEasing, overlay_progress},
    icons::IconName,
    theme::ActiveTheme as _,
};

const DURATION: Duration = Duration::from_millis(100);

pub(crate) fn animated_expand_chevron(
    id: gpui::ElementId,
    expanded: bool,
    size: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let angle = PI
        * overlay_progress(
            id,
            expanded,
            true,
            DURATION,
            OverlayEasing::EaseOut,
            window,
            cx,
        );
    chevron(size, angle, false)
}

fn chevron(size: Pixels, angle: f32, moving: bool) -> Canvas<()> {
    canvas(
        move |bounds, window, _| {
            if moving {
                crate::styling::request_visible_frame(bounds, window);
            }
        },
        move |bounds: Bounds<Pixels>, (), window, cx| {
            let center = bounds.center().scale(window.scale_factor());
            let transform = TransformationMatrix::unit()
                .translate(center)
                .rotate(radians(angle))
                .translate(-center);
            let inherited = window.text_style().color;
            let color = if inherited == gpui::black() {
                cx.theme().color.text_primary.into()
            } else {
                inherited
            };
            let _ = window.paint_svg(
                bounds,
                IconName::ChevronDown.path().into(),
                None,
                transform,
                color,
                cx,
            );
        },
    )
    .size(size)
    .flex_shrink_0()
}

/// The direction the chevron points at, mirroring Gravity's `direction` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ArrowToggleDirection {
    /// Point down. The default (`g-arrow-toggle_direction_bottom`).
    #[default]
    Bottom,
    /// Point up (`g-arrow-toggle_direction_top`).
    Top,
    /// Point left (`g-arrow-toggle_direction_left`).
    Left,
    /// Point right (`g-arrow-toggle_direction_right`).
    Right,
}

impl ArrowToggleDirection {
    /// All directions, in the order Gravity's stories document them.
    pub const ALL: [Self; 4] = [Self::Top, Self::Right, Self::Bottom, Self::Left];

    /// The Gravity CSS modifier name, e.g. `"bottom"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    fn angle(self) -> f32 {
        match self {
            Self::Bottom => 0.0,
            Self::Top => PI,
            Self::Left => FRAC_PI_2,
            Self::Right => -FRAC_PI_2,
        }
    }
}

struct ChevronMotion {
    direction: ArrowToggleDirection,
    reversing_start: ArrowToggleDirection,
    start: Instant,
    from: f32,
    to: f32,
    duration: Duration,
    shortening: f32,
}

impl ChevronMotion {
    fn settled(direction: ArrowToggleDirection, now: Instant) -> Self {
        Self {
            direction,
            reversing_start: direction,
            start: now,
            from: direction.angle(),
            to: direction.angle(),
            duration: Duration::ZERO,
            shortening: 1.0,
        }
    }

    fn progress(&self, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.start);
        if elapsed >= self.duration {
            return 1.0;
        }
        OverlayEasing::EaseOut.at(elapsed.as_secs_f32() / self.duration.as_secs_f32())
    }

    fn sample(&self, now: Instant) -> (f32, bool) {
        let progress = self.progress(now);
        (self.from + (self.to - self.from) * progress, progress < 1.0)
    }

    fn retarget(&mut self, direction: ArrowToggleDirection, now: Instant, duration: Duration) {
        if self.direction == direction {
            return;
        }
        let progress = self.progress(now);
        let from = self.from + (self.to - self.from) * progress;
        let canonical_start = if progress < 1.0 {
            from % TAU
        } else {
            self.direction.angle()
        };
        let mut delta = direction.angle() - canonical_start;
        if delta > PI {
            delta -= TAU;
        } else if delta < -PI {
            delta += TAU;
        }
        // CSS shortens a transition when its direction reverses before it has completed.
        let shortening = if progress < 1.0 && direction == self.reversing_start {
            (progress * self.shortening + (1.0 - self.shortening)).min(1.0)
        } else {
            1.0
        };
        *self = Self {
            direction,
            reversing_start: self.direction,
            start: now,
            from,
            to: from + delta,
            duration: duration.mul_f32(shortening),
            shortening,
        };
    }
}

/// A chevron that points in a configurable direction.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::ArrowToggle;
/// # use gravity_uikit::ArrowToggleDirection;
/// # fn build() -> impl gpui::IntoElement {
/// ArrowToggle::new()
///     .direction(ArrowToggleDirection::Right)
///     .size(20.0)
/// # }
/// ```
#[derive(IntoElement)]
pub struct ArrowToggle {
    id: Option<SharedString>,
    direction: ArrowToggleDirection,
    size: Pixels,
    duration: Duration,
}

impl ArrowToggle {
    /// A downward-pointing chevron at Gravity's default size (16px).
    pub fn new() -> Self {
        Self {
            id: None,
            direction: ArrowToggleDirection::Bottom,
            size: px(16.0),
            duration: DURATION,
        }
    }

    /// Keeps the animation state for this chevron across renders.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The direction to point at (Gravity `direction`, default `bottom`).
    pub fn direction(mut self, direction: ArrowToggleDirection) -> Self {
        self.direction = direction;
        self
    }

    /// The icon size in pixels (Gravity `size`, default 16).
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Sets the rotation duration, corresponding to `--g-arrow-toggle-transition-duration`.
    pub fn transition_duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }
}

impl Default for ArrowToggle {
    fn default() -> Self {
        Self::new()
    }
}

impl ArrowToggle {
    fn rotation(&self, window: &mut Window, cx: &mut App) -> (f32, bool) {
        if let Some(id) = &self.id {
            let now = cx.background_executor().now();
            let motion = window.use_keyed_state(
                ElementId::Name(format!("{id}-arrow-toggle").into()),
                cx,
                |_, _| ChevronMotion::settled(self.direction, now),
            );
            motion.update(cx, |motion, cx| {
                if motion.direction != self.direction
                    || now.saturating_duration_since(motion.start) < motion.duration
                {
                    if self.duration.is_zero()
                        || cx.reduce_motion()
                        || crate::prefers_reduced_motion(cx)
                    {
                        *motion = ChevronMotion::settled(self.direction, now);
                    } else {
                        motion.retarget(self.direction, now, self.duration);
                    }
                }
                motion.sample(now)
            })
        } else {
            (self.direction.angle(), false)
        }
    }
}

impl RenderOnce for ArrowToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (angle, moving) = self.rotation(window, cx);
        chevron(self.size, angle, moving)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[gpui::test]
    fn keyed_rotation_uses_frame_time_and_settles_when_motion_is_reduced(
        cx: &mut gpui::TestAppContext,
    ) {
        use ArrowToggleDirection::{Bottom, Top};
        struct Page(ArrowToggleDirection, (f32, bool));
        impl gpui::Render for Page {
            fn render(
                &mut self,
                window: &mut Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl IntoElement {
                self.1 = ArrowToggle::new()
                    .id("live")
                    .direction(self.0)
                    .rotation(window, cx);
                gpui::div()
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Full));
        let (page, cx) = cx.add_window_view(|_, _| Page(Bottom, (0., false)));
        let frame = |cx: &mut gpui::VisualTestContext, ms| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            cx.update(|_, cx| page.read(cx).1)
        };
        assert_eq!(frame(cx, 0), (0., false));
        page.update(cx, |page, cx| {
            page.0 = Top;
            cx.notify();
        });
        assert_eq!(frame(cx, 0), (0., true));
        let halfway = frame(cx, 50);
        assert!(halfway.1 && halfway.0 > FRAC_PI_2 && halfway.0 < PI);
        cx.update(|_, cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        assert_eq!(frame(cx, 0), (PI, false));
        cx.update(|_, cx| crate::set_motion_preference(cx, crate::MotionPreference::Full));
        assert_eq!(frame(cx, 1), (PI, false));
    }

    #[test]
    fn every_direction_has_a_css_name_and_angle() {
        assert_eq!(ArrowToggleDirection::ALL.len(), 4);
        assert_eq!(ArrowToggleDirection::Bottom.name(), "bottom");
        assert_eq!(ArrowToggleDirection::Top.name(), "top");
        assert_eq!(ArrowToggleDirection::Left.name(), "left");
        assert_eq!(ArrowToggleDirection::Right.name(), "right");
        assert_eq!(ArrowToggleDirection::Bottom.angle(), 0.0);
        assert_eq!(ArrowToggleDirection::Top.angle(), PI);
        assert_eq!(ArrowToggleDirection::Left.angle(), FRAC_PI_2);
        assert_eq!(ArrowToggleDirection::Right.angle(), -FRAC_PI_2);
    }

    #[test]
    fn direction_changes_take_the_short_path_and_reverse_without_a_jump() {
        use ArrowToggleDirection::*;
        let start = Instant::now();
        let mut motion = ChevronMotion::settled(Top, start);
        motion.retarget(Right, start, DURATION);
        assert_eq!(motion.from, PI);
        assert!((motion.to - PI - FRAC_PI_2).abs() < 0.00001);

        let halfway = start + DURATION / 2;
        let (before, moving) = motion.sample(halfway);
        assert!(moving);
        motion.retarget(Top, halfway, DURATION);
        assert_eq!(motion.sample(halfway), (before, true));
        assert!(motion.duration < DURATION);
        assert!((motion.sample(halfway + DURATION).0 - PI).abs() < 0.00001);
    }
}
