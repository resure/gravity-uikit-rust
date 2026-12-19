use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{App, ElementId, Global, Window};

/// How Gravity chooses reduced motion for overlays and toast notifications.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotionPreference {
    /// Follow the system accessibility setting where available.
    #[default]
    System,
    /// Use the full Gravity transitions.
    Full,
    /// Use the reduced-motion variants.
    Reduced,
}

impl Global for MotionPreference {}

/// Overrides the application-wide motion preference and refreshes the open windows.
pub fn set_motion_preference(cx: &mut App, preference: MotionPreference) {
    cx.set_global(preference);
    cx.refresh_windows();
}

/// Resolves the application preference. On macOS, `System` uses AppKit's accessibility setting.
pub fn prefers_reduced_motion(cx: &App) -> bool {
    match cx
        .try_global::<MotionPreference>()
        .copied()
        .unwrap_or_default()
    {
        MotionPreference::System => system_reduced_motion(),
        MotionPreference::Full => false,
        MotionPreference::Reduced => true,
    }
}

#[cfg(target_os = "macos")]
fn system_reduced_motion() -> bool {
    use std::ffi::{c_char, c_void};

    #[link(name = "objc")]
    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *const c_void;
        fn objc_msgSend();
    }

    // The GPUI app thread owns AppKit access, and these selectors return an object and a BOOL.
    unsafe {
        let workspace = objc_getClass(c"NSWorkspace".as_ptr());
        if workspace.is_null() {
            return false;
        }
        let send_object: unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let send_bool: unsafe extern "C" fn(*mut c_void, *const c_void) -> u8 =
            std::mem::transmute(objc_msgSend as *const ());
        let workspace = send_object(workspace, sel_registerName(c"sharedWorkspace".as_ptr()));
        send_bool(
            workspace,
            sel_registerName(c"accessibilityDisplayShouldReduceMotion".as_ptr()),
        ) != 0
    }
}

#[cfg(not(target_os = "macos"))]
fn system_reduced_motion() -> bool {
    false
}

/// An observable stage of an overlay's controlled visibility transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayTransition {
    /// The overlay started entering.
    Opening,
    /// The overlay reached its fully open state.
    Opened,
    /// The overlay started leaving.
    Closing,
    /// The overlay completed its exit.
    Closed,
}

pub(crate) type TransitionHandler = Rc<dyn Fn(OverlayTransition, &mut Window, &mut App)>;

pub(crate) struct MotionFrame {
    pub progress: f32,
    pub moving: bool,
    schedule_open: bool,
    events: [Option<OverlayTransition>; 2],
}

impl MotionFrame {
    pub fn schedule(&self, window: &Window, ready: impl FnOnce(&mut App) + 'static) {
        if self.schedule_open {
            window.on_next_frame(move |window, cx| {
                ready(cx);
                window.refresh();
            });
        } else if self.moving {
            window.request_animation_frame();
        }
    }

    pub fn notify(self, handler: Option<TransitionHandler>, window: &Window, cx: &mut App) {
        if let Some(handler) = handler
            && self.events.iter().any(Option::is_some)
        {
            window.defer(cx, move |window, cx| {
                for event in self.events.into_iter().flatten() {
                    handler(event, window, cx);
                }
            });
        }
    }
}

struct MotionSegment {
    started: Instant,
    from: f32,
    duration: Duration,
    easing: OverlayEasing,
}

impl MotionSegment {
    fn sample(&self, now: Instant, target: f32) -> f32 {
        let elapsed = now.saturating_duration_since(self.started);
        if elapsed >= self.duration {
            return target;
        }
        let time = elapsed.as_secs_f32() / self.duration.as_secs_f32();
        self.from + (target - self.from) * self.easing.at(time)
    }
}

#[derive(Clone, Copy)]
pub(crate) enum OverlayEasing {
    Ease,
    EaseInOut,
    EaseOut,
    Linear,
}

impl OverlayEasing {
    pub(crate) fn at(self, progress: f32) -> f32 {
        if progress == 0.0 || progress == 1.0 {
            return progress;
        }
        let (x1, y1, x2) = match self {
            Self::Ease => (0.25, 0.1, 0.25),
            Self::EaseInOut => (0.42, 0.0, 0.58),
            Self::EaseOut => (0.0, 0.0, 0.58),
            Self::Linear => return progress,
        };
        let bezier = |t: f32, p1, p2| {
            let rest = 1.0 - t;
            3.0 * rest * t * (rest * p1 + t * p2) + t * t * t
        };
        let (mut lower, mut upper) = (0.0, 1.0);
        for _ in 0..12 {
            let t = (lower + upper) * 0.5;
            if bezier(t, x1, x2) < progress {
                lower = t;
            } else {
                upper = t;
            }
        }
        bezier((lower + upper) * 0.5, y1, 1.0)
    }
}

#[derive(Default)]
pub(crate) struct OverlayMotion {
    open: bool,
    transition: Option<MotionSegment>,
}

impl OverlayMotion {
    pub(crate) fn settled(open: bool) -> Self {
        Self {
            open,
            transition: None,
        }
    }

    pub(crate) fn progress(
        &mut self,
        open: bool,
        animate: bool,
        now: Instant,
        duration: Duration,
        easing: OverlayEasing,
    ) -> f32 {
        let target = if open { 1.0 } else { 0.0 };
        if !animate || duration.is_zero() {
            self.open = open;
            self.transition = None;
            return target;
        }

        let previous_target = if self.open { 1.0 } else { 0.0 };
        let current = self.transition.as_ref().map_or(previous_target, |segment| {
            segment.sample(now, previous_target)
        });
        if self.open != open {
            self.open = open;
            let remaining = (target - current).abs();
            let segment_duration = duration.mul_f32(remaining);
            self.transition = (!segment_duration.is_zero()).then_some(MotionSegment {
                started: now,
                from: current,
                duration: segment_duration,
                easing,
            });
            if self.transition.is_none() {
                return target;
            }
        } else if current == target {
            self.transition = None;
        }
        current
    }

    pub(crate) fn frame(
        &mut self,
        open: bool,
        animate: bool,
        now: Instant,
        duration: Duration,
        easing: OverlayEasing,
    ) -> MotionFrame {
        let changed = self.open != open;
        let was_moving = self.is_transitioning();
        let progress = self.progress(open, animate, now, duration, easing);
        let moving = self.is_transitioning();
        MotionFrame {
            progress,
            moving,
            schedule_open: false,
            events: [
                changed.then_some(if open {
                    OverlayTransition::Opening
                } else {
                    OverlayTransition::Closing
                }),
                (!moving && (changed || was_moving)).then_some(if open {
                    OverlayTransition::Opened
                } else {
                    OverlayTransition::Closed
                }),
            ],
        }
    }

    pub(crate) fn is_transitioning(&self) -> bool {
        self.transition.is_some()
    }
}

#[derive(Default)]
pub(crate) struct FloatingMotion {
    visual: OverlayMotion,
    open: bool,
    opening_frame: Option<OpeningFrame>,
    // useFloatingTransition retains the overlay after a shortened reversal finishes.
    ends_at: Option<Instant>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OpeningFrame {
    Waiting,
    Ready,
}

impl FloatingMotion {
    pub fn ready_to_open(&mut self) {
        if self.opening_frame.is_some() {
            self.opening_frame = Some(OpeningFrame::Ready);
        }
    }

    pub fn update(
        &mut self,
        open: bool,
        animated: bool,
        now: Instant,
        duration: Duration,
        easing: OverlayEasing,
    ) -> MotionFrame {
        let changed = std::mem::replace(&mut self.open, open) != open;
        let was_moving = self.opening_frame.is_some() || self.ends_at.is_some();
        let schedule_open = changed && open && animated;
        if schedule_open {
            self.opening_frame = Some(OpeningFrame::Waiting);
            self.ends_at = None;
        }
        if open && animated && self.opening_frame == Some(OpeningFrame::Waiting) {
            return MotionFrame {
                progress: self.visual.progress(false, true, now, duration, easing),
                moving: true,
                schedule_open,
                events: [None, None],
            };
        }

        let initial = self.opening_frame.take().is_some();
        let starting = changed || initial;
        if starting {
            self.ends_at = animated.then_some(now + duration);
        }
        self.ends_at = self.ends_at.filter(|end| animated && now < *end);
        let moving = self.ends_at.is_some();
        let progress = self.visual.progress(open, animated, now, duration, easing);
        MotionFrame {
            progress,
            moving,
            schedule_open: false,
            events: [
                (starting && (open || !initial)).then_some(if open {
                    OverlayTransition::Opening
                } else {
                    OverlayTransition::Closing
                }),
                (!moving && (starting || was_moving)).then_some(if open {
                    OverlayTransition::Opened
                } else {
                    OverlayTransition::Closed
                }),
            ],
        }
    }
}

fn overlay_frame(
    id: ElementId,
    open: bool,
    animate: bool,
    duration: Duration,
    easing: OverlayEasing,
    window: &mut Window,
    cx: &mut App,
) -> MotionFrame {
    let motion = window.use_keyed_state(id, cx, |_, _| OverlayMotion::default());
    let frame = motion.update(cx, |motion, cx| {
        let animate = animate
            && (motion.open != open || motion.is_transitioning())
            && !cx.reduce_motion()
            && !prefers_reduced_motion(cx);
        motion.frame(
            open,
            animate,
            cx.background_executor().now(),
            duration,
            easing,
        )
    });
    if frame.moving {
        window.request_animation_frame();
    }
    frame
}

pub(crate) fn overlay_progress(
    id: ElementId,
    open: bool,
    animate: bool,
    duration: Duration,
    easing: OverlayEasing,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    overlay_frame(id, open, animate, duration, easing, window, cx).progress
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_fades_linearly_and_reverses_from_its_current_opacity() {
        let start = Instant::now();
        let duration = Duration::from_millis(100);
        let mut motion = OverlayMotion::settled(false);
        let sample = |motion: &mut OverlayMotion, open, elapsed| {
            motion.progress(
                open,
                true,
                start + Duration::from_millis(elapsed),
                duration,
                OverlayEasing::Linear,
            )
        };
        assert_eq!(sample(&mut motion, true, 0), 0.0);
        assert_eq!(sample(&mut motion, true, 50), 0.5);
        assert_eq!(sample(&mut motion, false, 50), 0.5);
        assert_eq!(sample(&mut motion, false, 75), 0.25);
        assert_eq!(sample(&mut motion, false, 100), 0.0);
    }

    #[test]
    fn reversed_transition_finishes_after_its_shortened_duration() {
        let start = Instant::now();
        let duration = Duration::from_millis(150);
        let easing = OverlayEasing::EaseOut;
        let mut motion = OverlayMotion::default();
        motion.frame(true, true, start, duration, easing);
        let reverse = start + duration / 2;
        let closing = motion.frame(false, true, reverse, duration, easing);
        assert_eq!(closing.events, [Some(OverlayTransition::Closing), None]);
        assert!(closing.progress > 0.0 && closing.progress < 1.0);
        let deadline = reverse + duration.mul_f32(closing.progress);
        let before = motion.frame(
            false,
            true,
            deadline - Duration::from_millis(1),
            duration,
            easing,
        );
        assert!(before.moving && before.progress > 0.0);
        let closed = motion.frame(false, true, deadline, duration, easing);
        assert_eq!(closed.progress, 0.0);
        assert_eq!(closed.events, [None, Some(OverlayTransition::Closed)]);
        assert_eq!(
            motion.frame(false, true, deadline, duration, easing).events,
            [None, None]
        );
    }

    #[test]
    fn immediate_transitions_report_both_phases_once() {
        let time = Instant::now();
        let duration = Duration::from_millis(150);
        let mut motion = OverlayMotion::default();
        let open = motion.frame(true, false, time, duration, OverlayEasing::EaseOut);
        assert_eq!(
            open.events,
            [
                Some(OverlayTransition::Opening),
                Some(OverlayTransition::Opened)
            ]
        );
        let close = motion.frame(false, false, time, duration, OverlayEasing::EaseOut);
        assert_eq!(
            close.events,
            [
                Some(OverlayTransition::Closing),
                Some(OverlayTransition::Closed)
            ]
        );
        let idle = motion.frame(false, false, time, duration, OverlayEasing::EaseOut);
        assert_eq!(idle.events, [None, None]);
    }

    const FLOATING_TEST_DURATION: Duration = Duration::from_millis(150);

    fn floating_sample(motion: &mut FloatingMotion, open: bool, now: Instant) -> MotionFrame {
        motion.update(
            open,
            true,
            now,
            FLOATING_TEST_DURATION,
            OverlayEasing::EaseOut,
        )
    }

    #[test]
    fn slow_initial_layout_leaves_the_full_popup_transition_after_the_first_frame() {
        let start = Instant::now();
        let first_paint = start + Duration::from_millis(250);
        let duration = Duration::from_millis(100);
        let mut motion = FloatingMotion::default();
        let frame = |motion: &mut FloatingMotion, now| {
            motion.update(true, true, now, duration, OverlayEasing::EaseOut)
        };
        assert!(frame(&mut motion, start).schedule_open);
        assert_eq!(frame(&mut motion, first_paint).progress, 0.0);
        motion.ready_to_open();
        let opening = frame(&mut motion, first_paint);
        assert_eq!(opening.progress, 0.0);
        assert_eq!(opening.events, [Some(OverlayTransition::Opening), None]);
        assert!(frame(&mut motion, first_paint + Duration::from_millis(99)).moving);
        let opened = frame(&mut motion, first_paint + duration);
        assert_eq!(opened.progress, 1.0);
        assert_eq!(opened.events, [None, Some(OverlayTransition::Opened)]);
    }

    #[test]
    fn interrupted_overlay_stays_mounted_after_the_fade_reaches_zero() {
        let mut motion = FloatingMotion::default();
        let start = Instant::now();
        let initial = floating_sample(&mut motion, true, start);
        assert_eq!(initial.progress, 0.0);
        assert!(initial.schedule_open);
        assert_eq!(initial.events, [None, None]);
        let first_frame = start + Duration::from_millis(16);
        assert_eq!(
            floating_sample(&mut motion, true, first_frame).events,
            [None, None]
        );
        motion.ready_to_open();
        assert_eq!(
            floating_sample(&mut motion, true, first_frame).events,
            [Some(OverlayTransition::Opening), None]
        );
        let close = first_frame + Duration::from_millis(20);
        let closing = floating_sample(&mut motion, false, close);
        assert!(closing.progress > 0.0);
        assert_eq!(closing.events, [Some(OverlayTransition::Closing), None]);

        let invisible = floating_sample(&mut motion, false, close + Duration::from_millis(110));
        assert_eq!(invisible.progress, 0.0);
        assert!(invisible.moving);
        assert_eq!(invisible.events, [None, None]);

        let closed = floating_sample(&mut motion, false, close + FLOATING_TEST_DURATION);
        assert!(!closed.moving);
        assert_eq!(closed.events, [None, Some(OverlayTransition::Closed)]);
    }

    #[test]
    fn reopening_a_closing_overlay_keeps_its_fade_and_restarts_its_lifecycle() {
        let mut motion = FloatingMotion::default();
        let start = Instant::now();
        floating_sample(&mut motion, true, start);
        motion.ready_to_open();
        floating_sample(&mut motion, true, start);
        let close = start + FLOATING_TEST_DURATION;
        assert_eq!(
            floating_sample(&mut motion, false, close).events,
            [Some(OverlayTransition::Closing), None]
        );
        let reopen = close + Duration::from_millis(60);
        let closing = floating_sample(&mut motion, false, reopen);
        let initial = floating_sample(&mut motion, true, reopen);
        assert_eq!(initial.progress, closing.progress);
        assert_eq!(initial.events, [None, None]);
        let first_frame = reopen + Duration::from_millis(16);
        let late_initial = floating_sample(&mut motion, true, first_frame);
        assert!(late_initial.progress < initial.progress);
        motion.ready_to_open();
        let opening = floating_sample(&mut motion, true, first_frame);
        assert_eq!(opening.progress, late_initial.progress);
        assert_eq!(opening.events, [Some(OverlayTransition::Opening), None]);

        let opaque = floating_sample(&mut motion, true, first_frame + Duration::from_millis(140));
        assert_eq!(opaque.progress, 1.0);
        assert!(opaque.moving);
        assert_eq!(opaque.events, [None, None]);

        let opened = floating_sample(&mut motion, true, first_frame + FLOATING_TEST_DURATION);
        assert!(!opened.moving);
        assert_eq!(opened.events, [None, Some(OverlayTransition::Opened)]);
    }

    #[test]
    fn closing_before_the_first_frame_cancels_the_start() {
        let mut motion = FloatingMotion::default();
        let start = Instant::now();
        let initial = floating_sample(&mut motion, true, start);
        assert!(initial.schedule_open);

        let close = start + Duration::from_millis(2);
        let closing = floating_sample(&mut motion, false, close);
        assert_eq!(closing.events, [None, None]);
        assert!(closing.moving);
        motion.ready_to_open();

        let closed = floating_sample(&mut motion, false, close + FLOATING_TEST_DURATION);
        assert_eq!(closed.progress, 0.0);
        assert_eq!(closed.events, [None, Some(OverlayTransition::Closed)]);
    }
}
