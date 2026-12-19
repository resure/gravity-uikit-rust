use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    Along, App, Axis, Bounds, ContentMask, DispatchPhase, Div, ElementId, HitboxBehavior,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Overflow,
    ParentElement, Pixels, Point, ScrollEvent, ScrollHandle, Size, Styled, Window, canvas, div,
    fill, point, prelude::FluentBuilder, px, size,
};

use crate::theme::{ActiveTheme, Direction, Theme};

use super::page_scroll::PageScroll;

const OVERLAY_WIDTH: Pixels = px(6.0);
const OVERLAY_LINGER: Duration = Duration::from_secs(1);
const OVERLAY_FADE: Duration = Duration::from_millis(400);
const MIN_THUMB: Pixels = px(26.0);
const TRACK_HOLD_DELAY: Duration = Duration::from_millis(500);
const TRACK_REPEAT_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Default)]
pub(crate) struct ScrollbarState {
    vertical: ScrollbarAxisState,
    horizontal: ScrollbarAxisState,
    region: RefCell<ScrollRegionLayout>,
    horizontal_direction: Cell<Option<Direction>>,
}

#[derive(Default)]
struct ScrollbarAxisState {
    gutter: Cell<Pixels>,
    drag_anchor: Cell<Option<Pixels>>,
    geometry: Cell<Option<ScrollbarGeometry>>,
    track: RefCell<TrackMotion>,
    frame_pending: Cell<bool>,
    last_position: Cell<Option<Pixels>>,
    last_activity: Cell<Option<Instant>>,
    visibility_timer_pending: Cell<bool>,
    rail_hovered: Cell<bool>,
}

impl ScrollbarState {
    pub(crate) fn gutter(&self) -> Pixels {
        self.vertical.gutter.get()
    }

    pub(crate) fn reserved_scrollbars(&self) -> Size<Pixels> {
        self.region.borrow().gutters
    }

    pub(crate) fn previous_horizontal_direction(&self, direction: Direction) -> Option<Direction> {
        self.horizontal_direction.replace(Some(direction))
    }

    fn along(&self, axis: Axis) -> &ScrollbarAxisState {
        match axis {
            Axis::Vertical => &self.vertical,
            Axis::Horizontal => &self.horizontal,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct ScrollRegionMeasurement {
    size: Size<Pixels>,
    applied: Size<Pixels>,
    overflow: Size<Pixels>,
    scrollbar_width: Pixels,
}

#[derive(Default)]
struct ScrollRegionLayout {
    gutters: Size<Pixels>,
    measurements: [Option<ScrollRegionMeasurement>; 2],
    settled: Option<ScrollRegionMeasurement>,
}

impl ScrollRegionLayout {
    fn update(&mut self, measurement: ScrollRegionMeasurement, viewport: Size<Pixels>) -> bool {
        if self.settled == Some(measurement) {
            return false;
        }
        self.settled = None;
        let natural = viewport + measurement.overflow;
        let needed = |axis, other: Pixels| {
            measurement.overflow.along(axis) > Pixels::ZERO
                && natural.along(axis) > (measurement.size.along(axis) - other).max(Pixels::ZERO)
        };
        let horizontal = needed(Axis::Horizontal, Pixels::ZERO);
        let vertical = needed(Axis::Vertical, Pixels::ZERO);
        let width = measurement.scrollbar_width;
        let mut gutters = size(
            if vertical || (horizontal && needed(Axis::Vertical, width)) {
                width
            } else {
                Pixels::ZERO
            },
            if horizontal || (vertical && needed(Axis::Horizontal, width)) {
                width
            } else {
                Pixels::ZERO
            },
        );
        // Percentage-sized content can alternately fit and overflow as the gutters change.
        if self.measurements[0] == Some(measurement)
            && let Some(previous) = self.measurements[1]
            && previous.size == measurement.size
            && previous.scrollbar_width == width
            && previous.applied == gutters
        {
            gutters = gutters.max(&measurement.applied);
            if gutters == measurement.applied {
                self.settled = Some(measurement);
            }
        }
        if self.measurements[1] != Some(measurement) {
            self.measurements = [self.measurements[1], Some(measurement)];
        }
        let changed = self.gutters != gutters;
        self.gutters = gutters;
        changed
    }
}

/// A draggable vertical scrollbar for an element tracked by a GPUI scroll handle.
#[derive(Clone, Default)]
pub struct VerticalScrollbar(Rc<ScrollbarState>);

impl VerticalScrollbar {
    /// The width to reserve with `Styled::scrollbar_width` when the element overflows.
    pub fn gutter(&self) -> Pixels {
        self.0.gutter()
    }

    /// Draws the scrollbar beside its tracked viewport, after the viewport in paint order.
    pub fn track(&self, scroll: &ScrollHandle, cx: &App) -> impl IntoElement + use<> {
        self.track_with_direction(scroll, Direction::Ltr, cx)
    }

    pub(crate) fn track_with_direction(
        &self,
        scroll: &ScrollHandle,
        direction: Direction,
        cx: &App,
    ) -> impl IntoElement + use<> {
        vertical_scrollbar_with_direction(scroll.clone(), self.0.clone(), cx.theme(), direction)
    }
}

/// A draggable bottom rail for a viewport tracked by a GPUI scroll handle.
#[derive(Clone, Default)]
pub struct HorizontalScrollbar(Rc<ScrollbarState>);

impl HorizontalScrollbar {
    /// Reserves a bottom rail around a viewport already tracking `scroll`.
    pub fn wrap(
        &self,
        mut viewport: impl IntoElement + Styled,
        scroll: &ScrollHandle,
        theme: &Theme,
        direction: Direction,
    ) -> Div {
        viewport.style().overflow.x = Some(Overflow::Scroll);
        viewport.style().restrict_scroll_to_axis = Some(true);
        let previous_direction = self.0.previous_horizontal_direction(direction);
        scroll_region(
            viewport,
            scroll.clone(),
            self.0.clone(),
            theme,
            direction,
            Pixels::ZERO,
            ScrollRegionAxes::Horizontal,
        )
        .child(horizontal_scroll_origin(
            scroll,
            previous_direction,
            direction,
        ))
    }
}

#[derive(Clone, Copy)]
struct ScrollbarGeometry {
    track: Bounds<Pixels>,
    thumb: Bounds<Pixels>,
    corner: Option<Bounds<Pixels>>,
    max_scroll: Pixels,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TrackSide {
    Before,
    After,
}

impl ScrollbarGeometry {
    fn new(
        viewport: Bounds<Pixels>,
        axis: Axis,
        scrollbar_width: Pixels,
        corner: Pixels,
        max_scroll: Pixels,
        scroll_position: Pixels,
        direction: Direction,
    ) -> Option<Self> {
        let cross = axis.invert();
        let length = viewport.size.along(axis) - corner;
        let width = viewport.size.along(cross).min(scrollbar_width);
        if max_scroll <= Pixels::ZERO || length <= Pixels::ZERO || width <= Pixels::ZERO {
            return None;
        }

        let origin = match (axis, direction) {
            (Axis::Vertical, Direction::Rtl) => viewport.origin,
            (Axis::Horizontal, Direction::Rtl) => {
                point(viewport.left() + corner, viewport.bottom() - width)
            }
            _ => viewport
                .origin
                .apply_along(cross, |start| start + viewport.size.along(cross) - width),
        };
        let track = Bounds::new(
            origin,
            viewport
                .size
                .apply_along(cross, |_| width)
                .apply_along(axis, |_| length),
        );
        let thumb_length = (length * (length / (length + max_scroll)))
            .round()
            .clamp(MIN_THUMB.min((length - px(4.0)).max(px(0.0))), length);
        let thumb = Bounds::new(track.origin, track.size.apply_along(axis, |_| thumb_length));
        let corner = (axis == Axis::Horizontal && corner > Pixels::ZERO).then(|| {
            let left = if direction.is_rtl() {
                viewport.left()
            } else {
                track.right()
            };
            Bounds::new(point(left, track.top()), size(corner, width))
        });
        let mut geometry = Self {
            track,
            thumb,
            corner,
            max_scroll,
        };
        geometry.thumb = geometry.thumb_at(axis, scroll_position);
        Some(geometry)
    }

    fn thumb_at(self, axis: Axis, scroll_position: Pixels) -> Bounds<Pixels> {
        let travel = self.track.size.along(axis) - self.thumb.size.along(axis);
        let progress = scroll_position.clamp(Pixels::ZERO, self.max_scroll) / self.max_scroll;
        Bounds::new(
            self.track
                .origin
                .apply_along(axis, |start| start + travel * progress),
            self.thumb.size,
        )
    }

    fn track_side(self, axis: Axis, pointer: Point<Pixels>, position: Pixels) -> Option<TrackSide> {
        if !self.track.contains(&pointer) {
            return None;
        }
        let thumb = self.thumb_at(axis, position);
        let track_start = self.track.origin.along(axis);
        let start = track_start + (thumb.origin.along(axis) - track_start).round();
        let pointer = pointer.along(axis);
        if pointer < start {
            Some(TrackSide::Before)
        } else if pointer >= start + thumb.size.along(axis) {
            Some(TrackSide::After)
        } else {
            None
        }
    }

    fn drag_scroll(self, axis: Axis, pointer: Pixels, anchor: Pixels, current: Pixels) -> Pixels {
        let thumb_length = self.thumb.size.along(axis);
        let travel = self.track.size.along(axis) - thumb_length;
        if travel == Pixels::ZERO {
            return current;
        }
        let position = pointer - self.track.origin.along(axis) - anchor.min(thumb_length);
        self.max_scroll * (position / travel).clamp(0.0, 1.0)
    }

    fn page_scroll(self, axis: Axis, side: TrackSide, current: Pixels) -> Pixels {
        let page = self.track.size.along(axis) * 0.875;
        let delta = match side {
            TrackSide::Before => -page,
            TrackSide::After => page,
        };
        (current + delta).clamp(Pixels::ZERO, self.max_scroll)
    }
}

#[derive(Clone, Copy)]
struct TrackPress {
    side: TrackSide,
    pointer: Point<Pixels>,
    next_repeat: Option<Instant>,
    require_active_window: bool,
}

#[derive(Default)]
struct TrackMotion {
    animation: Option<PageScroll>,
    press: Option<TrackPress>,
    last_position: Option<Pixels>,
}

impl TrackMotion {
    fn press(
        &mut self,
        axis: Axis,
        geometry: ScrollbarGeometry,
        pointer: Point<Pixels>,
        current: Pixels,
        now: Instant,
        active_window: bool,
    ) {
        let Some(side) = geometry.track_side(axis, pointer, current) else {
            return;
        };
        self.observe_position(current);
        self.last_position = Some(current);
        let target = geometry.page_scroll(axis, side, self.destination(current));
        self.set_destination(current, target, now);
        self.press = Some(TrackPress {
            side,
            pointer,
            next_repeat: (geometry.track_side(axis, pointer, target) == Some(side))
                .then_some(now + TRACK_HOLD_DELAY),
            require_active_window: active_window,
        });
    }

    fn destination(&self, position: Pixels) -> Pixels {
        self.animation.map_or(position, |scroll| scroll.target)
    }

    fn set_destination(&mut self, current: Pixels, target: Pixels, now: Instant) {
        if self.destination(current) == target {
            return;
        }
        let (offset, velocity, _) = self
            .animation
            .map_or((current, 0.0, false), |scroll| scroll.sample(now));
        self.animation = PageScroll::track(offset, target, now, velocity);
    }

    fn observe_position(&mut self, current: Pixels) {
        if self
            .last_position
            .is_some_and(|expected| (expected - current).abs() >= px(0.01))
        {
            *self = Self::default();
        }
    }

    fn move_pointer(
        &mut self,
        axis: Axis,
        geometry: ScrollbarGeometry,
        pointer: Point<Pixels>,
        current: Pixels,
        now: Instant,
    ) {
        let destination = self.destination(current);
        if let Some(press) = &mut self.press {
            if press.pointer == pointer {
                return;
            }
            press.pointer = pointer;
            if geometry.track_side(axis, pointer, current) == Some(press.side)
                && geometry.track_side(axis, pointer, destination) == Some(press.side)
            {
                press.next_repeat.get_or_insert(now + TRACK_REPEAT_INTERVAL);
            } else {
                press.next_repeat = None;
            }
        }
    }

    fn advance(
        &mut self,
        axis: Axis,
        geometry: ScrollbarGeometry,
        current: Pixels,
        now: Instant,
        active_window: bool,
    ) -> Pixels {
        self.observe_position(current);
        if self
            .press
            .is_some_and(|press| press.require_active_window && !active_window)
        {
            self.press = None;
        }
        let destination = self
            .destination(current)
            .clamp(Pixels::ZERO, geometry.max_scroll);
        if let Some(press) = &mut self.press
            && let Some(due) = press.next_repeat
            && due <= now
        {
            let target = geometry.page_scroll(axis, press.side, destination);
            let part = geometry.track_side(axis, press.pointer, destination);
            press.next_repeat = (target != destination && part == Some(press.side)).then_some(
                if due + TRACK_REPEAT_INTERVAL > now {
                    due + TRACK_REPEAT_INTERVAL
                } else {
                    now + TRACK_REPEAT_INTERVAL
                },
            );
            // Chromium can finish one queued repeat when the destination thumb reaches the pointer.
            if target != destination
                && (part == Some(press.side)
                    || (part.is_none() && geometry.track.contains(&press.pointer)))
            {
                self.set_destination(current, target, now);
            }
        }
        let position = if let Some(scroll) = self.animation {
            let (position, _, running) = scroll.sample(now);
            if !running {
                self.animation = None;
            }
            position.clamp(Pixels::ZERO, geometry.max_scroll)
        } else {
            current
        };
        self.last_position = Some(position);
        position
    }

    fn needs_frame(&self) -> bool {
        self.animation.is_some() || self.press.is_some_and(|press| press.next_repeat.is_some())
    }
}

type VerticalMetrics = Rc<dyn Fn(&App) -> (Pixels, Pixels)>;
type VerticalScrollTo = Rc<dyn Fn(Pixels, &mut App)>;

#[derive(Clone)]
enum ScrollbarTarget {
    Tracked(ScrollHandle),
    Vertical {
        bottom_inset: Pixels,
        metrics: VerticalMetrics,
        scroll_to: VerticalScrollTo,
    },
}

impl ScrollbarTarget {
    fn offset(&self, cx: &App) -> Point<Pixels> {
        match self {
            Self::Tracked(scroll) => scroll.offset(),
            Self::Vertical { metrics, .. } => point(Pixels::ZERO, -metrics(cx).1),
        }
    }

    fn set_offset(&self, offset: Point<Pixels>, cx: &mut App) {
        match self {
            Self::Tracked(scroll) => scroll.set_offset(offset),
            Self::Vertical { scroll_to, .. } => scroll_to(-offset.y, cx),
        }
    }
}

pub(super) fn vertical_scrollbar_for_layout<Read, Write>(
    state: Rc<ScrollbarState>,
    theme: &Theme,
    direction: Direction,
    bottom_inset: Pixels,
    metrics: Read,
    scroll_to: Write,
) -> impl IntoElement + use<Read, Write>
where
    Read: Fn(&App) -> (Pixels, Pixels) + 'static,
    Write: Fn(Pixels, &mut App) + 'static,
{
    scroll_bar(
        Axis::Vertical,
        ScrollbarTarget::Vertical {
            bottom_inset,
            metrics: Rc::new(metrics),
            scroll_to: Rc::new(scroll_to),
        },
        state,
        theme,
        direction,
        None,
    )
}

fn schedule_track_frame(
    axis: Axis,
    scroll: &ScrollbarTarget,
    state: &Rc<ScrollbarState>,
    window: &Window,
) {
    if state.along(axis).frame_pending.replace(true) {
        return;
    }
    let state = Rc::downgrade(state);
    let scroll = scroll.clone();
    window.on_next_frame(move |window, cx| {
        let Some(state) = state.upgrade() else {
            return;
        };
        let axis_state = state.along(axis);
        axis_state.frame_pending.set(false);
        let Some(geometry) = axis_state.geometry.get() else {
            return;
        };
        let offset = scroll.offset(cx);
        let current = -offset.along(axis);
        let mut track = axis_state.track.borrow_mut();
        let position = track.advance(
            axis,
            geometry,
            current,
            Instant::now(),
            window.is_window_active(),
        );
        if position != current {
            scroll.set_offset(offset.apply_along(axis, |_| -position), cx);
            window.refresh();
        }
        if track.needs_frame() {
            schedule_track_frame(axis, &scroll, &state, window);
        }
    });
}

pub(crate) fn overlay_scroll(
    id: &str,
    window: &mut Window,
    cx: &mut App,
) -> (ScrollHandle, Rc<ScrollbarState>) {
    window
        .use_keyed_state(
            ElementId::Name(format!("{id}-scroll-handle").into()),
            cx,
            |_, _| (ScrollHandle::new(), Rc::new(ScrollbarState::default())),
        )
        .read(cx)
        .clone()
}

pub(super) fn scroll_handle_on_wheel(
    scroll: &ScrollHandle,
    event: &ScrollEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let delta = event.delta.pixel_delta(window.line_height());
    let current = scroll.offset();
    let max = scroll.max_offset();
    let target = point(
        (current.x + delta.x).clamp(-max.x, Pixels::ZERO),
        (current.y + delta.y).clamp(-max.y, Pixels::ZERO),
    );
    if target != current {
        scroll.set_offset(target);
        window.refresh();
        cx.stop_propagation();
    }
}

/// Keeps a horizontal scroll container anchored to its logical start across direction and width changes.
pub fn horizontal_scroll_origin(
    scroll: &ScrollHandle,
    previous_direction: Option<Direction>,
    direction: Direction,
) -> impl IntoElement + use<> {
    let scroll = scroll.clone();
    let previous_max = scroll.max_offset().x;
    let previous_right = previous_max + scroll.offset().x;
    canvas(
        move |_, window, cx| {
            let max = scroll.max_offset().x;
            let current = scroll.offset();
            let x = match (direction, previous_direction) {
                (Direction::Rtl, Some(Direction::Rtl)) if max == previous_max => current.x,
                (Direction::Rtl, Some(Direction::Rtl)) => (previous_right - max).min(Pixels::ZERO),
                (Direction::Rtl, _) => -max,
                (Direction::Ltr, Some(Direction::Rtl)) => Pixels::ZERO,
                (Direction::Ltr, _) => current.x,
            };
            if x != current.x {
                scroll.set_offset(point(x, current.y));
                window.defer(cx, |window, _| window.refresh());
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_0()
}

pub fn scroll_panel_on_key(
    scroll: &ScrollHandle,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    vertical_scroll_on_key(scroll, event, false, window, cx);
}

pub(super) fn is_scroll_key(event: &KeyDownEvent) -> bool {
    matches!(
        event.keystroke.key.as_str(),
        "up" | "down" | "left" | "right" | "space" | "pageup" | "pagedown" | "home" | "end"
    )
}

pub(super) fn link_scroll_key(event: &KeyDownEvent, window: &Window) -> bool {
    is_scroll_key(event)
        && !window.default_prevented()
        && window
            .context_stack()
            .last()
            .is_some_and(|context| context.contains(super::link::LINK_CONTEXT))
}

pub fn focused_scroll_panel_on_key(
    scroll: &ScrollHandle,
    focus: &gpui::FocusHandle,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let focused = focus.is_focused(window) || link_scroll_key(event, window);
    vertical_scroll_on_key(scroll, event, focused, window, cx);
}

pub(super) fn focused_two_axis_scroll_on_key(
    scroll: &ScrollHandle,
    focus: &gpui::FocusHandle,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if window.default_prevented() {
        return;
    }
    if matches!(event.keystroke.key.as_str(), "left" | "right") {
        if focus.is_focused(window) || link_scroll_key(event, window) {
            scroll_horizontal_on_key(scroll, event, window, cx);
        }
    } else {
        focused_scroll_panel_on_key(scroll, focus, event, window, cx);
    }
}

fn vertical_target(
    key: &str,
    modifiers: gpui::Modifiers,
    focused: bool,
    current: Pixels,
    height: Pixels,
    max: Pixels,
) -> Option<Pixels> {
    let page = height * 0.875;
    let target = if focused && key == "space" && modifiers == gpui::Modifiers::shift() {
        current + page
    } else if modifiers.modified() {
        return None;
    } else {
        match key {
            "up" if focused => current + px(40.0),
            "down" if focused => current - px(40.0),
            "space" if focused => current - page,
            "pageup" => current + page,
            "pagedown" => current - page,
            "home" => Pixels::ZERO,
            "end" => -max,
            _ => return None,
        }
    };
    Some(target.clamp(-max, Pixels::ZERO))
}

pub(super) fn vertical_scroll_on_key(
    scroll: &ScrollHandle,
    event: &KeyDownEvent,
    focused: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let current = scroll.offset();
    let Some(target) = vertical_target(
        &event.keystroke.key,
        event.keystroke.modifiers,
        focused,
        current.y,
        scroll.bounds().size.height,
        scroll.max_offset().y,
    ) else {
        return;
    };
    if target == current.y {
        return;
    }
    scroll.set_offset(point(current.x, target));
    window.refresh();
    window.prevent_default();
    cx.stop_propagation();
}

pub fn scroll_horizontal_on_key(
    scroll: &ScrollHandle,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let key = &event.keystroke;
    if key.modifiers.modified() {
        return;
    }
    let delta = match key.key.as_str() {
        "left" => px(40.0),
        "right" => px(-40.0),
        _ => return,
    };
    let offset = scroll.offset();
    let x = (offset.x + delta).clamp(-scroll.max_offset().x, Pixels::ZERO);
    if offset.x != x {
        scroll.set_offset(point(x, offset.y));
        window.refresh();
        window.prevent_default();
        cx.stop_propagation();
    }
}

pub(crate) fn vertical_scrollbar_with_direction(
    scroll: ScrollHandle,
    state: Rc<ScrollbarState>,
    theme: &Theme,
    direction: Direction,
) -> impl IntoElement + use<> {
    scroll_bar(
        Axis::Vertical,
        ScrollbarTarget::Tracked(scroll),
        state,
        theme,
        direction,
        None,
    )
}

pub(crate) fn two_axis_scroll_region(
    viewport: impl IntoElement + Styled,
    scroll: ScrollHandle,
    state: Rc<ScrollbarState>,
    theme: &Theme,
    direction: Direction,
    radius: Pixels,
) -> Div {
    scroll_region(
        viewport,
        scroll,
        state,
        theme,
        direction,
        radius,
        ScrollRegionAxes::Both,
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScrollRegionAxes {
    Horizontal,
    Both,
}

fn scroll_region(
    viewport: impl IntoElement + Styled,
    scroll: ScrollHandle,
    state: Rc<ScrollbarState>,
    theme: &Theme,
    direction: Direction,
    radius: Pixels,
    axes: ScrollRegionAxes,
) -> Div {
    let gutters = state.reserved_scrollbars();
    let scrollbar_width = theme.scrollbar_width;
    let measure_scroll = scroll.clone();
    let measure_state = state.clone();
    div()
        .relative()
        .flex()
        .flex_col()
        .min_h_0()
        .min_w_0()
        .pb(gutters.height)
        .when(direction.is_rtl(), |region| region.pl(gutters.width))
        .when(!direction.is_rtl(), |region| region.pr(gutters.width))
        .child(viewport.flex_auto().min_h_0().min_w_0())
        .child(
            canvas(
                move |bounds, window, cx| {
                    let viewport = measure_scroll.bounds().size;
                    let max = measure_scroll.max_offset();
                    let mut overflow = gpui::size(max.x, max.y);
                    if axes == ScrollRegionAxes::Horizontal {
                        overflow.height = Pixels::ZERO;
                    }
                    let measured = ScrollRegionMeasurement {
                        size: bounds.size,
                        applied: gutters,
                        overflow,
                        scrollbar_width,
                    };
                    if measure_state.region.borrow_mut().update(measured, viewport) {
                        window.defer(cx, |window, _| window.refresh());
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
        .when(axes == ScrollRegionAxes::Both, |region| {
            region.child(scroll_bar(
                Axis::Vertical,
                ScrollbarTarget::Tracked(scroll.clone()),
                state.clone(),
                theme,
                direction,
                Some((gutters, radius)),
            ))
        })
        .child(scroll_bar(
            Axis::Horizontal,
            ScrollbarTarget::Tracked(scroll),
            state,
            theme,
            direction,
            Some((gutters, radius)),
        ))
}

fn scroll_bar(
    axis: Axis,
    scroll: ScrollbarTarget,
    state: Rc<ScrollbarState>,
    theme: &Theme,
    direction: Direction,
    reserved: Option<(Size<Pixels>, Pixels)>,
) -> impl IntoElement + use<> {
    draw_scroll_bar(axis, scroll, state, theme, direction, reserved, false)
}

pub(crate) fn overlay_scrollbar(
    scroll: ScrollHandle,
    state: Rc<ScrollbarState>,
    theme: &Theme,
    direction: Direction,
    axis: Axis,
) -> impl IntoElement + use<> {
    draw_scroll_bar(
        axis,
        ScrollbarTarget::Tracked(scroll),
        state,
        theme,
        direction,
        None,
        true,
    )
}

fn draw_scroll_bar(
    axis: Axis,
    scroll: ScrollbarTarget,
    state: Rc<ScrollbarState>,
    theme: &Theme,
    direction: Direction,
    reserved: Option<(Size<Pixels>, Pixels)>,
    overlay: bool,
) -> impl IntoElement + use<> {
    let scrollbar_width = theme.scrollbar_width;
    let rail_width = if overlay {
        scrollbar_width.min(OVERLAY_WIDTH)
    } else {
        scrollbar_width
    };
    let track_color = theme.color.scroll_track;
    let corner_color = theme.color.scroll_corner;
    let thumb_color = theme.color.scroll_handle;
    let hover_color = theme.color.scroll_handle_hover;
    let layout_scroll = scroll.clone();
    let layout_state = state.clone();

    canvas(
        move |bounds, window, cx| {
            let (viewport, corner, visible, max_scroll, position) = match &layout_scroll {
                ScrollbarTarget::Tracked(scroll) => {
                    let (viewport, corner, visible) = reserved.map_or_else(
                        || {
                            (
                                scroll.bounds(),
                                if overlay
                                    && scroll.max_offset().along(axis.invert()) > Pixels::ZERO
                                {
                                    rail_width
                                } else {
                                    layout_state.along(axis.invert()).gutter.get()
                                },
                                true,
                            )
                        },
                        |(gutters, _)| {
                            (
                                bounds,
                                gutters.along(axis),
                                gutters.along(axis.invert()) > Pixels::ZERO,
                            )
                        },
                    );
                    (
                        viewport,
                        corner,
                        visible,
                        scroll.max_offset().along(axis),
                        -scroll.offset().along(axis),
                    )
                }
                ScrollbarTarget::Vertical {
                    bottom_inset,
                    metrics,
                    ..
                } => {
                    let (max_scroll, position) = metrics(cx);
                    (bounds, *bottom_inset, true, max_scroll, position)
                }
            };
            let geometry = visible
                .then(|| {
                    ScrollbarGeometry::new(
                        viewport, axis, rail_width, corner, max_scroll, position, direction,
                    )
                })
                .flatten();
            let layout_state = layout_state.along(axis);
            if reserved.is_none() {
                let gutter = if geometry.is_some() {
                    scrollbar_width
                } else {
                    Pixels::ZERO
                };
                if layout_state.gutter.replace(gutter) != gutter {
                    window.defer(cx, |window, _| window.refresh());
                }
            }
            layout_state.geometry.set(geometry);
            if overlay
                && layout_state
                    .last_position
                    .replace(geometry.map(|_| position))
                    .is_some_and(|last| last != position)
            {
                layout_state.last_activity.set(Some(Instant::now()));
            }
            if geometry.is_none() {
                layout_state.drag_anchor.set(None);
                *layout_state.track.borrow_mut() = TrackMotion::default();
            }
            geometry.map(|geometry| {
                let corner = geometry.corner.filter(|_| !overlay).map(|corner| {
                    window.insert_hitbox(corner, HitboxBehavior::BlockMouseExceptScroll)
                });
                let behavior = if overlay {
                    HitboxBehavior::Normal
                } else {
                    HitboxBehavior::BlockMouseExceptScroll
                };
                let hitbox = window.insert_hitbox(geometry.track, behavior);
                (geometry, viewport, hitbox, corner)
            })
        },
        move |_, layout, window, cx| {
            let Some((geometry, viewport, hitbox, corner)) = layout else {
                return;
            };
            let thumb_hovered =
                hitbox.is_hovered(window) && geometry.thumb.contains(&window.mouse_position());
            let paint = |window: &mut Window, bounds, color| {
                if let Some((_, radius)) = reserved.filter(|(_, radius)| *radius > Pixels::ZERO) {
                    window.with_content_mask(Some(ContentMask { bounds }), |window| {
                        window.paint_quad(fill(viewport, color).corner_radii(radius));
                    });
                } else {
                    window.paint_quad(fill(bounds, color));
                }
            };
            let axis_state = state.along(axis);
            let dragging = axis_state.drag_anchor.get().is_some();
            let mut thumb = if thumb_hovered || dragging {
                hover_color
            } else {
                thumb_color
            };
            if overlay {
                let rail_hovered = hitbox.is_hovered(window);
                axis_state.rail_hovered.set(rail_hovered);
                thumb.a *= overlay_opacity(
                    &state,
                    axis,
                    rail_hovered || dragging,
                    crate::prefers_reduced_motion(cx),
                    window,
                    cx,
                );
                if thumb.a > 0.0 {
                    window.paint_quad(fill(geometry.thumb, thumb).corner_radii(rail_width / 2.0));
                }
            } else {
                if let Some(corner) = geometry.corner {
                    paint(window, corner, track_color);
                    paint(window, corner, corner_color);
                }
                paint(window, geometry.track, track_color);
                paint(window, geometry.thumb, thumb);
            }
            if reserved.is_some()
                && let ScrollbarTarget::Tracked(scroll) = &scroll
            {
                let scroll = scroll.clone();
                let hitbox = hitbox.clone();
                let corner = corner.clone();
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble
                        || !(hitbox.should_handle_scroll(window)
                            || corner
                                .as_ref()
                                .is_some_and(|corner| corner.should_handle_scroll(window)))
                    {
                        return;
                    }
                    scroll_handle_on_wheel(&scroll, event, window, cx);
                });
            }

            let press_state = state.clone();
            let press_scroll = scroll.clone();
            let press_hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Left
                    || !press_hitbox.is_hovered(window)
                {
                    return;
                }

                let axis_state = press_state.along(axis);
                let mut track = axis_state.track.borrow_mut();
                let offset = press_scroll.offset(cx);
                let current = -offset.along(axis);
                let now = Instant::now();
                let thumb_pressed = geometry.thumb.contains(&event.position);
                if overlay && !thumb_pressed {
                    return;
                }
                if thumb_pressed || (cfg!(target_os = "macos") && event.modifiers.alt) {
                    *track = TrackMotion::default();
                    let pointer = event.position.along(axis);
                    let anchor = if thumb_pressed {
                        pointer - geometry.thumb.origin.along(axis)
                    } else {
                        let center = geometry.thumb.size.along(axis) / 2.0;
                        let position = geometry.drag_scroll(axis, pointer, center, current);
                        press_scroll.set_offset(offset.apply_along(axis, |_| -position), cx);
                        center
                    };
                    axis_state.drag_anchor.set(Some(anchor));
                } else {
                    axis_state.drag_anchor.set(None);
                    track.press(
                        axis,
                        geometry,
                        event.position,
                        current,
                        now,
                        window.is_window_active(),
                    );
                    if track.needs_frame() {
                        schedule_track_frame(axis, &press_scroll, &press_state, window);
                    }
                }
                window.prevent_default();
                window.refresh();
                cx.stop_propagation();
            });

            let move_state = state.clone();
            let move_scroll = scroll.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let axis_state = move_state.along(axis);
                if let Some(anchor) = axis_state.drag_anchor.get() {
                    if event.dragging() {
                        let offset = move_scroll.offset(cx);
                        move_scroll.set_offset(
                            offset.apply_along(axis, |offset| {
                                -geometry.drag_scroll(
                                    axis,
                                    event.position.along(axis),
                                    anchor,
                                    -offset,
                                )
                            }),
                            cx,
                        );
                        cx.stop_propagation();
                    } else {
                        axis_state.drag_anchor.set(None);
                    }
                    window.refresh();
                } else {
                    let mut track = axis_state.track.borrow_mut();
                    if track.press.is_some() {
                        if event.dragging() {
                            track.move_pointer(
                                axis,
                                geometry,
                                event.position,
                                -move_scroll.offset(cx).along(axis),
                                Instant::now(),
                            );
                            if track.needs_frame() {
                                schedule_track_frame(axis, &move_scroll, &move_state, window);
                            }
                            cx.stop_propagation();
                        } else {
                            track.press = None;
                        }
                    }
                    let rail_hovered = hitbox.is_hovered(window);
                    if overlay && axis_state.rail_hovered.replace(rail_hovered) != rail_hovered {
                        axis_state.last_activity.set(Some(Instant::now()));
                        window.refresh();
                    }
                    let hovered = rail_hovered && geometry.thumb.contains(&event.position);
                    if thumb_hovered != hovered {
                        window.refresh();
                    }
                }
            });

            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                    return;
                }
                let axis_state = state.along(axis);
                let released_track = axis_state.track.borrow_mut().press.take().is_some();
                if let Some(anchor) = axis_state.drag_anchor.take() {
                    let offset = scroll.offset(cx);
                    scroll.set_offset(
                        offset.apply_along(axis, |offset| {
                            -geometry.drag_scroll(axis, event.position.along(axis), anchor, -offset)
                        }),
                        cx,
                    );
                    window.refresh();
                    cx.stop_propagation();
                } else if released_track {
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

fn overlay_opacity(
    state: &Rc<ScrollbarState>,
    axis: Axis,
    engaged: bool,
    reduced_motion: bool,
    window: &Window,
    cx: &App,
) -> f32 {
    if engaged {
        return 1.0;
    }
    let axis_state = state.along(axis);
    let Some(activity) = axis_state.last_activity.get() else {
        return 0.0;
    };
    let elapsed = activity.elapsed();
    if let Some(delay) = OVERLAY_LINGER.checked_sub(elapsed) {
        if !axis_state.visibility_timer_pending.replace(true) {
            let state = Rc::downgrade(state);
            window
                .spawn(cx, async move |cx| {
                    cx.background_executor().timer(delay).await;
                    if let Some(state) = state.upgrade() {
                        state.along(axis).visibility_timer_pending.set(false);
                        let _ = cx.update(|window, _| window.refresh());
                    }
                })
                .detach();
        }
        return 1.0;
    }
    let progress = (elapsed - OVERLAY_LINGER).as_secs_f32() / OVERLAY_FADE.as_secs_f32();
    if reduced_motion || progress >= 1.0 {
        return 0.0;
    }
    window.request_animation_frame();
    1.0 - progress
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::DEFAULT_SCROLLBAR_WIDTH as WIDTH;

    #[test]
    fn arrow_steps_clamp_at_both_edges() {
        let step = |key, current| {
            vertical_target(
                key,
                gpui::Modifiers::default(),
                true,
                px(current),
                px(132.0),
                px(258.0),
            )
            .unwrap()
        };
        assert_eq!(step("down", -245.0), px(-258.0));
        assert_eq!(step("down", -258.0), px(-258.0));
        assert_eq!(step("up", -15.0), px(0.0));
        assert_eq!(step("up", 0.0), px(0.0));
    }

    #[test]
    fn focused_panel_scroll_keys_respect_edges_and_child_controls() {
        use gpui::Modifiers;
        let target = |key, modifiers, focused| {
            vertical_target(key, modifiers, focused, px(-100.0), px(160.0), px(220.0))
        };
        let plain = Modifiers::default();
        assert_eq!(target("up", plain, true), Some(px(-60.0)));
        assert_eq!(target("down", plain, true), Some(px(-140.0)));
        assert_eq!(target("space", plain, true), Some(px(-220.0)));
        assert_eq!(target("space", Modifiers::shift(), true), Some(px(0.0)));
        assert_eq!(target("down", Modifiers::shift(), true), None);
        for key in ["up", "down", "space"] {
            assert_eq!(target(key, plain, false), None);
        }
        assert_eq!(target("pagedown", plain, false), Some(px(-220.0)));
    }

    fn measure_region(content: Size<Pixels>, layout: &mut ScrollRegionLayout) -> bool {
        let size = size(px(320.0), px(240.0));
        let viewport = size - layout.gutters;
        layout.update(
            ScrollRegionMeasurement {
                size,
                applied: layout.gutters,
                scrollbar_width: WIDTH,
                overflow: (content - viewport).max(&Size::default()),
            },
            viewport,
        )
    }

    #[test]
    fn region_reserves_either_axis_and_removes_both_when_the_content_fits() {
        let none = Size::default();
        let horizontal = size(Pixels::ZERO, WIDTH);
        let vertical = size(WIDTH, Pixels::ZERO);
        let both = size(WIDTH, WIDTH);
        let mut layout = ScrollRegionLayout::default();
        for (content, stages) in [
            (size(px(312.0), px(480.0)), [vertical, both]),
            (size(px(312.0), px(232.0)), [none, none]),
            (size(px(700.0), px(232.0)), [horizontal, both]),
            (size(px(290.0), px(480.0)), [vertical, vertical]),
            (size(px(700.0), px(208.0)), [horizontal, horizontal]),
        ] {
            for expected in stages {
                measure_region(content, &mut layout);
                assert_eq!(layout.gutters, expected);
            }
            assert!(!measure_region(content, &mut layout));
        }
    }

    #[test]
    fn region_stabilizes_when_flexible_content_decreases_with_both_gutters() {
        let outer = size(px(320.0), px(240.0));
        let mut layout = ScrollRegionLayout::default();
        for _ in 0..8 {
            let viewport = outer - layout.gutters;
            measure_region(viewport.map(|value| value * 1.01), &mut layout);
        }
        assert_eq!(layout.gutters, size(WIDTH, WIDTH));
        let viewport = outer - layout.gutters;
        assert!(!measure_region(
            viewport.map(|value| value * 1.01),
            &mut layout
        ));
        assert!(measure_region(size(px(305.0), px(225.0)), &mut layout));
        assert_eq!(layout.gutters, Size::default());
    }

    #[test]
    fn theme_width_changes_both_reserved_gutters_and_rail_geometry() {
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(320.0), px(240.0)));
        let mut layout = ScrollRegionLayout::default();
        for width in [WIDTH, px(24.0), Pixels::ZERO] {
            assert!(layout.update(
                ScrollRegionMeasurement {
                    size: bounds.size,
                    applied: layout.gutters,
                    overflow: size(px(240.0), px(240.0)),
                    scrollbar_width: width,
                },
                bounds.size - layout.gutters,
            ));
            assert_eq!(layout.gutters, size(width, width));
            let horizontal = ScrollbarGeometry::new(
                bounds,
                Axis::Horizontal,
                width,
                layout.gutters.width,
                px(240.0),
                Pixels::ZERO,
                Direction::Rtl,
            );
            assert_eq!(
                horizontal.and_then(|rail| rail.corner.map(|corner| corner.size)),
                (width > Pixels::ZERO).then_some(size(width, width)),
            );
        }
    }

    fn motion_geometry() -> ScrollbarGeometry {
        ScrollbarGeometry::new(
            Bounds::new(
                point(Pixels::ZERO, Pixels::ZERO),
                size(px(300.0), px(240.0)),
            ),
            Axis::Vertical,
            WIDTH,
            WIDTH,
            px(2172.0),
            Pixels::ZERO,
            Direction::Ltr,
        )
        .unwrap()
    }

    #[test]
    fn releasing_a_track_click_keeps_its_animation_and_cancels_repeats() {
        let mut motion = TrackMotion::default();
        let geometry = motion_geometry();
        let axis = Axis::Vertical;
        let start = Instant::now();
        motion.press(
            axis,
            geometry,
            point(px(295.0), px(146.0)),
            Pixels::ZERO,
            start,
            true,
        );
        motion.press = None;
        let position = motion.advance(
            axis,
            geometry,
            Pixels::ZERO,
            start + Duration::from_millis(75),
            true,
        );
        assert!(position > px(50.0) && position < px(110.0));
        let settled = motion.advance(axis, geometry, position, start + TRACK_HOLD_DELAY, true);
        assert_eq!(settled, px(199.5));
        assert!(!motion.needs_frame());
    }

    #[test]
    fn a_held_track_stops_at_the_pointer_and_finishes_its_queued_page() {
        let geometry = motion_geometry();
        let axis = Axis::Vertical;
        let start = Instant::now();
        for (pointer, final_offset) in [
            (31.0, 199.5),
            (63.0, 798.0),
            (146.0, 1596.0),
            (190.0, 1995.0),
        ] {
            let mut motion = TrackMotion::default();
            let mut position = Pixels::ZERO;
            motion.press(
                axis,
                geometry,
                point(px(295.0), px(pointer)),
                position,
                start,
                true,
            );
            for elapsed in (0..=1300).step_by(10) {
                let now = start + Duration::from_millis(elapsed);
                position = motion.advance(axis, geometry, position, now, true);
                motion.move_pointer(axis, geometry, point(px(295.0), px(pointer)), position, now);
                if elapsed == 490 {
                    assert_eq!(position, px(199.5));
                }
            }
            assert_eq!(
                position,
                px(final_offset),
                "thumb stop for pointer at {pointer}px"
            );
            assert!(!motion.needs_frame());
        }
    }

    #[test]
    fn pointer_and_external_scroll_changes_interrupt_track_repeats() {
        let geometry = motion_geometry();
        let axis = Axis::Vertical;
        let start = Instant::now();
        let mut motion = TrackMotion::default();
        motion.press(
            axis,
            geometry,
            point(px(295.0), px(146.0)),
            Pixels::ZERO,
            start,
            true,
        );
        motion.move_pointer(
            axis,
            geometry,
            point(px(200.0), px(146.0)),
            Pixels::ZERO,
            start + Duration::from_millis(30),
        );
        let paused = start + Duration::from_millis(650);
        let position = motion.advance(axis, geometry, Pixels::ZERO, paused, true);
        assert_eq!(position, px(199.5));
        assert!(!motion.needs_frame());
        motion.move_pointer(
            axis,
            geometry,
            point(px(295.0), px(146.0)),
            position,
            paused,
        );
        let repeat = paused + TRACK_REPEAT_INTERVAL;
        motion.advance(axis, geometry, position, repeat, true);
        assert_eq!(motion.destination(position), px(399.0));
        let scrolled = px(225.0);
        assert_eq!(
            motion.advance(axis, geometry, scrolled, repeat, true),
            scrolled
        );
        assert!(!motion.needs_frame());
    }

    #[test]
    fn horizontal_rail_leaves_space_for_the_vertical_rail_and_reaches_both_ends() {
        let viewport = Bounds::new(point(px(5.0), px(10.0)), size(px(240.0), px(100.0)));
        for (direction, left_gap) in [(Direction::Ltr, Pixels::ZERO), (Direction::Rtl, WIDTH)] {
            let geometry = ScrollbarGeometry::new(
                viewport,
                Axis::Horizontal,
                WIDTH,
                WIDTH,
                px(240.0),
                px(120.0),
                direction,
            )
            .unwrap();
            assert_eq!(
                geometry.track.origin,
                point(viewport.left() + left_gap, viewport.bottom() - WIDTH)
            );
            assert_eq!(geometry.thumb.size, size(px(111.0), WIDTH));
            assert_eq!(geometry.track.right(), viewport.right() - WIDTH + left_gap);
            assert_eq!(geometry.thumb.left(), px(63.5) + left_gap);
            let corner_left = if direction.is_rtl() {
                viewport.left()
            } else {
                viewport.right() - WIDTH
            };
            assert_eq!(
                geometry.corner,
                Some(Bounds::new(
                    point(corner_left, viewport.bottom() - WIDTH),
                    size(WIDTH, WIDTH)
                ))
            );
            assert_eq!(
                geometry.drag_scroll(Axis::Horizontal, px(5.0), px(8.0), px(120.0)),
                px(0.0)
            );
            assert_eq!(
                geometry.drag_scroll(Axis::Horizontal, px(240.0), px(8.0), px(120.0)),
                px(240.0)
            );
        }
    }

    #[test]
    fn scrolling_sizes_and_positions_the_thumb() {
        let viewport = Bounds::new(point(px(5.0), px(10.0)), size(px(80.0), px(100.0)));
        assert!(
            ScrollbarGeometry::new(
                viewport,
                Axis::Vertical,
                WIDTH,
                Pixels::ZERO,
                Pixels::ZERO,
                Pixels::ZERO,
                Direction::Ltr
            )
            .is_none()
        );
        let geometry = ScrollbarGeometry::new(
            viewport,
            Axis::Vertical,
            WIDTH,
            Pixels::ZERO,
            px(300.0),
            px(75.0),
            Direction::Ltr,
        )
        .unwrap();
        assert_eq!(geometry.track.right(), viewport.right());
        assert_eq!(geometry.thumb.size, size(WIDTH, MIN_THUMB));
        assert_eq!(geometry.thumb.top(), px(28.5));
        assert_eq!(geometry.corner, None);
    }

    #[test]
    fn short_vertical_rails_keep_thumb_travel() {
        let viewport = Bounds::new(point(px(0.0), px(0.0)), size(px(200.0), px(28.0)));
        let geometry = ScrollbarGeometry::new(
            viewport,
            Axis::Vertical,
            WIDTH,
            px(12.0),
            px(48.0),
            Pixels::ZERO,
            Direction::Ltr,
        )
        .unwrap();
        assert_eq!(geometry.track.size.height, px(16.0));
        assert_eq!(
            geometry.drag_scroll(Axis::Vertical, px(12.0), px(8.0), Pixels::ZERO),
            px(48.0)
        );
    }

    #[test]
    fn dragging_keeps_the_grab_point_and_clamps_to_the_track_ends() {
        let viewport = Bounds::new(point(px(5.0), px(10.0)), size(px(80.0), px(100.0)));
        let geometry = ScrollbarGeometry::new(
            viewport,
            Axis::Vertical,
            WIDTH,
            Pixels::ZERO,
            px(9900.0),
            Pixels::ZERO,
            Direction::Ltr,
        )
        .unwrap();
        let anchor = px(5.0);
        assert_eq!(geometry.thumb.size.height, MIN_THUMB);
        assert_eq!(
            geometry.drag_scroll(Axis::Vertical, px(15.0), anchor, Pixels::ZERO),
            Pixels::ZERO
        );
        assert_eq!(
            geometry.drag_scroll(Axis::Vertical, px(52.0), anchor, Pixels::ZERO),
            px(4950.0)
        );
        assert_eq!(
            geometry.drag_scroll(Axis::Vertical, px(200.0), anchor, Pixels::ZERO),
            px(9900.0)
        );
        assert_eq!(
            geometry.page_scroll(Axis::Vertical, TrackSide::After, px(9850.0)),
            px(9900.0)
        );
    }

    #[test]
    fn track_click_pages_use_the_viewport_inside_the_rails() {
        let viewport = Bounds::new(point(px(24.0), px(24.0)), size(px(300.0), px(240.0)));
        let vertical = ScrollbarGeometry::new(
            viewport,
            Axis::Vertical,
            WIDTH,
            WIDTH,
            px(2172.0),
            Pixels::ZERO,
            Direction::Ltr,
        )
        .unwrap();
        let horizontal = ScrollbarGeometry::new(
            viewport,
            Axis::Horizontal,
            WIDTH,
            WIDTH,
            px(792.0),
            Pixels::ZERO,
            Direction::Ltr,
        )
        .unwrap();
        assert_eq!(vertical.thumb.size.height, MIN_THUMB);
        assert_eq!(horizontal.thumb.size.width, px(77.0));
        assert_eq!(
            vertical
                .drag_scroll(Axis::Vertical, px(170.0), MIN_THUMB / 2.0, Pixels::ZERO)
                .round(),
            px(1430.0)
        );
        assert_eq!(
            vertical.page_scroll(Axis::Vertical, TrackSide::After, Pixels::ZERO),
            px(199.5)
        );
        assert_eq!(
            horizontal.page_scroll(Axis::Horizontal, TrackSide::After, Pixels::ZERO),
            px(252.0)
        );
    }
}
