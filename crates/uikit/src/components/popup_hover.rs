use std::time::{Duration, Instant};

use gpui::{Bounds, Pixels, Point, Task};

use super::PopupSide;

const POINTER_BUFFER: f32 = 0.5;
const MIN_POINTER_SPEED: f32 = 0.1;
pub(super) const TRAVEL_TIMEOUT: Duration = Duration::from_millis(40);

pub(super) struct HoverGeometry {
    pub anchor: Bounds<Pixels>,
    pub panel: Bounds<Pixels>,
    pub side: PopupSide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HoverRegion {
    Surface,
    Bridge,
    Travel,
    Outside,
}

#[derive(Default)]
pub(super) struct HoverPath {
    origin: Option<Point<Pixels>>,
    last: Option<(Point<Pixels>, Instant)>,
    pub timeout: Option<Task<()>>,
}

impl HoverPath {
    pub(super) fn region(
        &mut self,
        position: Point<Pixels>,
        on_anchor: bool,
        on_panel: bool,
        geometry: Option<&HoverGeometry>,
        now: Instant,
    ) -> HoverRegion {
        self.timeout = None;
        if on_anchor {
            self.origin = Some(position);
            self.last = None;
            return HoverRegion::Surface;
        }

        if on_panel {
            self.origin = None;
            self.last = None;
            return HoverRegion::Surface;
        }

        let Some(geometry) = geometry else {
            self.clear();
            return HoverRegion::Outside;
        };
        if geometry.in_bridge(position) {
            self.last = None;
            return HoverRegion::Bridge;
        }

        if self
            .origin
            .is_some_and(|origin| geometry.in_triangle(origin, position))
            && self.last.is_none_or(|(previous, at)| {
                let delta = position - previous;
                let distance = f32::from(delta.x).hypot(f32::from(delta.y));
                let millis = now.saturating_duration_since(at).as_secs_f32() * 1000.0;
                distance >= millis * MIN_POINTER_SPEED
            })
        {
            self.last = Some((position, now));
            HoverRegion::Travel
        } else {
            self.clear();
            HoverRegion::Outside
        }
    }

    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }
}

impl HoverGeometry {
    fn axes(&self, position: Point<Pixels>) -> (f32, f32) {
        let x = f32::from(position.x);
        let y = f32::from(position.y);
        match self.side {
            PopupSide::Bottom => (y, x),
            PopupSide::Top => (-y, x),
            PopupSide::Right => (x, y),
            PopupSide::Left => (-x, y),
        }
    }

    fn extents(&self, bounds: Bounds<Pixels>) -> ((f32, f32), (f32, f32)) {
        let (along_a, across_a) = self.axes(bounds.origin);
        let (along_b, across_b) = self.axes(bounds.bottom_right());
        (
            (along_a.min(along_b), along_a.max(along_b)),
            (across_a.min(across_b), across_a.max(across_b)),
        )
    }

    fn in_bridge(&self, position: Point<Pixels>) -> bool {
        let ((_, anchor_edge), anchor_width) = self.extents(self.anchor);
        let ((panel_edge, _), panel_width) = self.extents(self.panel);
        let (along, across) = self.axes(position);
        let cross_range = if panel_width.1 - panel_width.0 > anchor_width.1 - anchor_width.0 {
            anchor_width
        } else {
            panel_width
        };
        along >= anchor_edge - 1.0
            && along <= panel_edge + 1.0
            && across >= cross_range.0
            && across <= cross_range.1
    }

    fn in_triangle(&self, origin: Point<Pixels>, position: Point<Pixels>) -> bool {
        let (start, cross) = self.axes(origin);
        let (along, across) = self.axes(position);
        let ((near, far), (low, high)) = self.extents(self.panel);
        if along < start - POINTER_BUFFER || along > far + POINTER_BUFFER || near <= start {
            return false;
        }
        let fraction = ((along - start) / (near - start)).clamp(0.0, 1.0);
        let min = cross + (low - cross) * fraction - POINTER_BUFFER;
        let max = cross + (high - cross) * fraction + POINTER_BUFFER;
        (min..=max).contains(&across)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    fn rect(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(width), px(height)),
        }
    }

    #[test]
    fn keeps_diagonal_travel_and_the_bridge_across_resolved_sides() {
        let down = HoverGeometry {
            anchor: rect(10., 10., 30., 20.),
            panel: rect(10., 80., 110., 55.),
            side: PopupSide::Bottom,
        };
        let origin = point(px(36.), px(29.));
        assert!(down.in_bridge(point(px(30.), px(54.))));
        assert!(down.in_triangle(origin, point(px(64.), px(54.))));
        assert!(!down.in_triangle(origin, point(px(90.), px(43.))));
        assert!(!down.in_triangle(origin, point(px(32.), px(4.))));

        let left = HoverGeometry {
            anchor: rect(105., 20., 20., 30.),
            panel: rect(5., 20., 50., 105.),
            side: PopupSide::Left,
        };
        let now = Instant::now();
        let mut path = HoverPath::default();
        let region = |path: &mut HoverPath, x, y, anchor, panel, millis| {
            path.region(
                point(px(x), px(y)),
                anchor,
                panel,
                Some(&left),
                now + Duration::from_millis(millis),
            )
        };
        assert_eq!(
            region(&mut path, 106., 46., true, false, 0),
            HoverRegion::Surface
        );
        assert_eq!(
            region(&mut path, 87., 64., false, false, 3),
            HoverRegion::Travel
        );
        assert_eq!(
            region(&mut path, 86., 64., false, false, 30),
            HoverRegion::Outside
        );
        assert_eq!(
            region(&mut path, 77., 31., false, false, 40),
            HoverRegion::Bridge
        );
        assert_eq!(
            region(&mut path, 45., 62., false, true, 45),
            HoverRegion::Surface
        );
        assert_eq!(
            region(&mut path, 85., 90., false, false, 48),
            HoverRegion::Outside
        );
    }
}
