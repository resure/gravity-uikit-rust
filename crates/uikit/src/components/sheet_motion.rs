use std::{
    cell::Cell,
    time::{Duration, Instant},
};

use gpui::{Pixels, Point, px};

use crate::components::overlay::{MotionFrame, OverlayEasing, OverlayMotion};

pub(super) const TRANSITION: Duration = Duration::from_millis(300);
const DISMISS_DISTANCE: Pixels = px(50.0);
const FLICK_ACCELERATION: f32 = 0.08;
const REVERSAL_ACCELERATION: f32 = -0.02;

#[derive(Default)]
pub(super) struct SheetMotion {
    reveal: OverlayMotion,
    was_open: bool,
    pub height: Cell<Pixels>,
    drag: Option<Drag>,
    pub awaiting_direction: Cell<bool>,
    pub content_drag: Option<Pixels>,
    return_start: Option<Instant>,
    position: Pixels,
    dismiss_immediately: bool,
}

struct Drag {
    start: Pixels,
    latest: Option<(Point<Pixels>, Instant)>,
    acceleration: f32,
}

impl SheetMotion {
    pub fn begin_drag(&mut self, y: Pixels, now: Instant, animate: bool) {
        self.position = self.offset(now, animate);
        self.drag = Some(Drag {
            start: y - self.position,
            latest: None,
            acceleration: 0.0,
        });
        self.return_start = None;
    }

    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn drag_to(&mut self, pointer: Point<Pixels>, now: Instant) {
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        self.position = (pointer.y - drag.start).clamp(Pixels::ZERO, self.height.get());
        if let Some((previous, at)) = drag.latest {
            // GPUI replays drag events while the macOS pointer is stationary.
            if previous == pointer {
                return;
            }
            let elapsed = (now.saturating_duration_since(at).as_secs_f32() * 1000.0).max(1.0);
            drag.acceleration = f32::from(pointer.y - previous.y) / elapsed.powi(2);
        }
        drag.latest = Some((pointer, now));
    }

    pub fn end_drag(&mut self, now: Instant) -> bool {
        self.content_drag = None;
        let Some(drag) = self.drag.take() else {
            return false;
        };
        self.return_start = Some(now);
        if self.position == Pixels::ZERO || drag.latest.is_none() {
            return false;
        }
        self.dismiss_immediately = self.position >= self.height.get();
        self.dismiss_immediately
            || drag.acceleration > FLICK_ACCELERATION
            || (self.position > DISMISS_DISTANCE && drag.acceleration >= REVERSAL_ACCELERATION)
    }

    pub fn cancel_drag(&mut self, now: Instant) {
        self.content_drag = None;
        self.drag = None;
        self.return_start = Some(now);
    }

    fn offset(&self, now: Instant, animate: bool) -> Pixels {
        match self.return_start {
            Some(start) if animate => {
                let elapsed = now.saturating_duration_since(start).as_secs_f32();
                let progress = (elapsed / TRANSITION.as_secs_f32()).min(1.0);
                self.position * (1.0 - OverlayEasing::Ease.at(progress))
            }
            Some(_) => Pixels::ZERO,
            None => self.position,
        }
    }

    pub fn frame(
        &mut self,
        open: bool,
        animate: bool,
        now: Instant,
    ) -> (MotionFrame, Pixels, bool) {
        let immediate_exit = std::mem::take(&mut self.dismiss_immediately) && !open;
        if self.was_open && !open {
            self.position = self.offset(now, animate);
            self.content_drag = None;
            self.drag = None;
            self.return_start = None;
        } else if !self.was_open && open && self.position > Pixels::ZERO {
            self.return_start = Some(now);
        }
        self.was_open = open;

        let frame = self.reveal.frame(
            open,
            animate && !immediate_exit,
            now,
            TRANSITION,
            OverlayEasing::Ease,
        );
        let offset = self.offset(now, animate);
        if (!open && frame.progress == 0.0)
            || (self.return_start.is_some() && offset == Pixels::ZERO)
        {
            self.position = Pixels::ZERO;
            self.return_start = None;
        }
        let moving = frame.moving || self.return_start.is_some();
        (frame, offset, moving)
    }

    pub fn veil_opacity(&self, reveal: f32, offset: Pixels) -> f32 {
        let height = self.height.get();
        if height <= Pixels::ZERO {
            return reveal;
        }
        reveal * (1.0 - offset / height).clamp(0.0, 1.0)
    }

    pub fn panel_offset(&self, offset: Pixels, reduced_motion: bool) -> Pixels {
        if reduced_motion && !self.dragging() {
            return Pixels::ZERO;
        }
        offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::point;

    #[test]
    fn short_drag_returns_and_accepted_drag_follows_its_release_position() {
        let mut sheet = SheetMotion::default();
        let start = Instant::now();
        sheet.height.set(px(220.0));
        assert_eq!(sheet.frame(true, false, start).0.progress, 1.0);
        sheet.begin_drag(px(40.0), start, true);
        sheet.drag_to(point(Pixels::ZERO, px(72.0)), start);
        assert!(!sheet.end_drag(start));
        assert_eq!(sheet.frame(true, true, start).1, px(32.0));
        let mid_time = start + TRANSITION / 2;
        let middle = sheet.frame(true, true, mid_time).1;
        assert!(middle > Pixels::ZERO && middle < px(32.0));
        sheet.begin_drag(px(60.0), mid_time, true);
        sheet.drag_to(point(Pixels::ZERO, px(60.0)), mid_time);
        assert!((sheet.frame(true, true, mid_time).1 - middle).abs() < px(0.01));
        assert!(!sheet.end_drag(mid_time));
        assert_eq!(
            sheet.frame(true, true, mid_time + TRANSITION).1,
            Pixels::ZERO
        );

        let later = mid_time + TRANSITION;
        sheet.begin_drag(px(40.0), later, true);
        sheet.drag_to(point(Pixels::ZERO, px(110.0)), later);
        assert!(sheet.end_drag(later));
        assert_eq!(sheet.frame(false, true, later).1, px(70.0));
        let (reveal, offset, _) = sheet.frame(false, true, later + TRANSITION / 2);
        assert!(reveal.progress > 0.0 && reveal.progress < 1.0);
        assert_eq!(offset, px(70.0));
        assert_eq!(sheet.frame(false, true, later + TRANSITION).0.progress, 0.0);
    }

    #[test]
    fn reduced_motion_returns_to_rest_immediately_and_fades_from_the_drag_opacity() {
        let mut sheet = SheetMotion::default();
        let start = Instant::now();
        sheet.height.set(px(200.0));
        sheet.frame(true, false, start);
        sheet.begin_drag(px(10.0), start, true);
        sheet.drag_to(point(Pixels::ZERO, px(40.0)), start);
        let (frame, offset, _) = sheet.frame(true, true, start);
        assert_eq!(sheet.panel_offset(offset, true), px(30.0));
        assert_eq!(sheet.veil_opacity(frame.progress, offset), 0.85);

        assert!(!sheet.end_drag(start));
        let (frame, offset, _) = sheet.frame(true, true, start + TRANSITION / 2);
        assert_eq!(sheet.panel_offset(offset, true), Pixels::ZERO);
        let opacity = sheet.veil_opacity(frame.progress, offset);
        assert!(opacity > 0.85 && opacity < 1.0);
    }

    #[test]
    fn release_after_a_pause_keeps_the_last_move_direction() {
        let mut sheet = SheetMotion::default();
        let start = Instant::now();
        let next_move = start + Duration::from_millis(10);
        let release = start + Duration::from_millis(180);
        sheet.height.set(px(200.0));
        sheet.frame(true, false, start);
        sheet.begin_drag(px(100.0), start, true);
        sheet.drag_to(point(Pixels::ZERO, px(110.0)), start);
        sheet.drag_to(point(Pixels::ZERO, px(142.0)), next_move);
        sheet.drag_to(point(Pixels::ZERO, px(142.0)), release);
        assert!(sheet.end_drag(release));

        let start = release + TRANSITION;
        let next_move = start + Duration::from_millis(10);
        let release = start + Duration::from_millis(180);
        sheet.frame(true, true, start);
        sheet.begin_drag(px(100.0), start, true);
        sheet.drag_to(point(Pixels::ZERO, px(205.0)), start);
        sheet.drag_to(point(Pixels::ZERO, px(170.0)), next_move);
        sheet.drag_to(point(Pixels::ZERO, px(170.0)), release);
        assert!(!sheet.end_drag(release));
        assert_eq!(sheet.frame(true, true, release).1, px(70.0));
        assert_eq!(
            sheet.frame(true, true, release + TRANSITION).1,
            Pixels::ZERO
        );
    }

    #[test]
    fn full_height_drag_skips_only_the_exit_it_requested() {
        let mut sheet = SheetMotion::default();
        let start = Instant::now();
        sheet.height.set(px(200.0));
        sheet.frame(true, false, start);
        sheet.begin_drag(px(10.0), start, true);
        sheet.drag_to(point(Pixels::ZERO, px(210.0)), start);
        assert!(sheet.end_drag(start));
        let (frame, _, moving) = sheet.frame(false, true, start);
        assert_eq!(frame.progress, 0.0);
        assert!(!moving);

        sheet.frame(true, false, start);
        sheet.begin_drag(px(10.0), start, true);
        sheet.drag_to(point(Pixels::ZERO, px(210.0)), start);
        assert!(sheet.end_drag(start));
        sheet.frame(true, true, start);
        let (frame, _, moving) = sheet.frame(false, true, start + TRANSITION);
        assert_eq!(frame.progress, 1.0);
        assert!(moving);
    }
}
