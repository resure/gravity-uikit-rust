use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, App, Axis, Bounds, ElementId, IntoElement, KeyDownEvent, Pixels, RenderOnce,
    ScrollHandle, SharedString, Window, canvas, div, point, prelude::*, px,
};

use crate::components::scroll_container::{ScrollAxes, container_scrollbar, track_scroll_input};
use crate::components::scrollbar::{ScrollbarState, scroll_panel_on_key};
use crate::styling::keyboard_focus_ring;
use crate::theme::{ActiveTheme, direction};

mod window;

pub(super) use window::nearest_scroll_offset;
use window::{Measurement, VirtualWindow, aligned_offset, valid_height};

pub(super) fn reveal_measured_row(
    scroll: ScrollHandle,
    index: usize,
    window: &Window,
    cx: &mut App,
) {
    // The scroll handle receives the current row bounds during prepaint.
    window.defer(cx, move |window, _| {
        let Some(row) = scroll.bounds_for_item(index) else {
            return;
        };
        let viewport = scroll.bounds();
        let offset = scroll.offset();
        let top = nearest_scroll_offset(
            row.top() - viewport.top(),
            row.bottom() - viewport.top(),
            -offset.y,
            viewport.size.height,
        );
        let y = -top.clamp(Pixels::ZERO, scroll.max_offset().height);
        if y != offset.y {
            scroll.set_offset(point(offset.x, y));
            window.refresh();
        }
    });
}

/// A keyed row for Gravity UI's standalone Virtualizer. Keys are unique across the viewport's tree.
pub struct VirtualizerRow {
    key: SharedString,
    estimate: Pixels,
    children: Vec<Self>,
}

impl VirtualizerRow {
    /// Set a stable key and an estimate of the height of this row.
    pub fn new(key: impl Into<SharedString>, estimated_height: Pixels) -> Self {
        Self {
            key: key.into(),
            estimate: valid_height(estimated_height),
            children: Vec::new(),
        }
    }

    /// Append nested rows with their own height estimates.
    pub fn children(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children.extend(children);
        self
    }
}

/// Information about the row being rendered.
pub struct VirtualizerItem<'a> {
    /// The row's index in its level.
    pub index: usize,
    /// The stable key.
    pub key: &'a SharedString,
    /// The parent row, when nested.
    pub parent_key: Option<&'a SharedString>,
    /// The nesting depth, starting at zero.
    pub depth: usize,
}

/// How a scroll request aligns with the viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VirtualizerAlignment {
    /// Put the start at the top edge.
    Start,
    /// Center the requested row or offset.
    Center,
    /// Put the end at the bottom edge.
    End,
    /// Reveal by the nearest edge.
    #[default]
    Auto,
}

#[derive(Clone, Copy)]
enum Request {
    Index(usize, VirtualizerAlignment),
    Offset(Pixels, VirtualizerAlignment),
}

const SCROLL_SETTLED_FRAMES: u8 = 3;
const SCROLL_MAX_FRAMES: u8 = 20;

struct IndexWatch {
    index: usize,
    key: SharedString,
    align: VirtualizerAlignment,
    frames: u8,
    settled_frames: u8,
}

impl IndexWatch {
    fn new(model: &VirtualWindow, index: usize, align: VirtualizerAlignment) -> Option<Self> {
        let (index, key) = model.root_key(index)?;
        Some(Self {
            index,
            key: key.clone(),
            align,
            frames: 0,
            settled_frames: 0,
        })
    }

    fn step(&mut self, model: &VirtualWindow, top: Pixels, height: Pixels) -> Option<Pixels> {
        let (index, key) = model.root_key(self.index)?;
        if index != self.index || *key != self.key {
            return None;
        }
        self.frames += 1;
        let max = (model.total - height).max(Pixels::ZERO);
        let offset = model
            .offset_for_index(index, top, height, self.align)
            .clamp(Pixels::ZERO, max);
        if (offset - top).abs() <= px(1.0) {
            self.settled_frames += 1;
            Some(top)
        } else {
            self.settled_frames = 0;
            Some(offset)
        }
    }

    fn is_watching(&self) -> bool {
        self.settled_frames < SCROLL_SETTLED_FRAMES && self.frames < SCROLL_MAX_FRAMES
    }
}

#[derive(Default)]
struct State {
    scroll: ScrollHandle,
    scrollbar: Rc<ScrollbarState>,
    request: Option<Request>,
    watch: Option<IndexWatch>,
    measurements: Vec<Option<Measurement>>,
    flow_heights: HashMap<SharedString, Pixels>,
    previous_rows: Option<Rc<[VirtualizerRow]>>,
    anchor: Option<(SharedString, Pixels)>,
    width: Pixels,
    changed: bool,
    has_loader: bool,
    loading: bool,
    requested_more: bool,
    offset: Pixels,
}

impl State {
    fn update_rows(&mut self, rows: &Rc<[VirtualizerRow]>, measure: bool) {
        let rows_changed = self
            .previous_rows
            .as_ref()
            .is_none_or(|previous| !Rc::ptr_eq(previous, rows));
        if !measure {
            self.measurements.clear();
        } else if rows_changed {
            let retained: HashMap<_, _> = self
                .previous_rows
                .iter()
                .flat_map(|previous| previous.iter().zip(self.measurements.iter().copied()))
                .filter_map(|(row, sample)| sample.map(|sample| (&row.key, sample)))
                .collect();
            self.measurements = rows
                .iter()
                .map(|row| retained.get(&row.key).copied())
                .collect();
        } else {
            self.measurements.resize(rows.len(), None);
        }
        if rows_changed {
            self.previous_rows = Some(rows.clone());
        }
    }

    fn cancel_scroll_request(&mut self) {
        self.request = None;
        self.watch = None;
    }

    fn resolved_top(&mut self, model: &VirtualWindow, height: Pixels, window: &Window) -> Pixels {
        let raw_top = -self.scroll.offset().y;
        let request = self.request.take();
        if let Some(Request::Index(index, align)) = request {
            self.watch = IndexWatch::new(model, index, align);
        }
        let requested_top = match request {
            Some(Request::Offset(offset, align)) => {
                let align = if align == VirtualizerAlignment::Auto {
                    if offset >= raw_top + height {
                        VirtualizerAlignment::End
                    } else {
                        VirtualizerAlignment::Start
                    }
                } else {
                    align
                };
                Some(aligned_offset(offset, offset, raw_top, height, align))
            }
            _ => self.watch.take().and_then(|mut watch| {
                let offset = watch.step(model, raw_top, height)?;
                if watch.is_watching() {
                    self.watch = Some(watch);
                    window.request_animation_frame();
                }
                Some(offset)
            }),
        };
        let mut top = requested_top.unwrap_or(raw_top);
        if requested_top.is_none()
            && raw_top == self.offset
            && let Some((key, intra_row)) = self.anchor.as_ref()
            && let Some(entry) = model.entries.iter().find(|entry| entry.row.key == *key)
        {
            top = entry.start + (*intra_row).min(entry.height);
        }
        top = top.clamp(Pixels::ZERO, (model.total - height).max(Pixels::ZERO));
        if top != raw_top {
            self.scroll.set_offset(point(Pixels::ZERO, -top));
        }
        let first_visible = model
            .entries
            .partition_point(|entry| entry.start + entry.height <= top);
        self.anchor = model
            .entries
            .get(first_visible)
            .map(|entry| (entry.row.key.clone(), (top - entry.start).max(Pixels::ZERO)));
        top
    }

    fn request_more(
        &mut self,
        has_loader: bool,
        loading: bool,
        scrolled_near_end: bool,
        fits_viewport: bool,
    ) -> bool {
        let loader_changed = std::mem::replace(&mut self.has_loader, has_loader) != has_loader;
        let loading_changed = std::mem::replace(&mut self.loading, loading) != loading;
        if loader_changed || loading_changed {
            self.requested_more = loading;
        }
        if !has_loader || loading || self.requested_more {
            return false;
        }
        self.requested_more =
            scrolled_near_end || (fits_viewport && (loader_changed || loading_changed));
        self.requested_more
    }
}

/// Imperative scroll commands and viewport observations for one Virtualizer.
#[derive(Clone, Default)]
pub struct VirtualizerHandle(Rc<RefCell<State>>);

impl VirtualizerHandle {
    /// Scroll a top-level row into view. An out-of-range index is clamped.
    pub fn scroll_to_index(&self, index: usize, align: VirtualizerAlignment, window: &mut Window) {
        let mut state = self.0.borrow_mut();
        state.watch = None;
        state.request = Some(Request::Index(index, align));
        window.refresh();
    }

    /// Scroll to a pixel offset using the requested alignment.
    pub fn scroll_to_offset(
        &self,
        offset: Pixels,
        align: VirtualizerAlignment,
        window: &mut Window,
    ) {
        let mut state = self.0.borrow_mut();
        state.watch = None;
        state.request = Some(Request::Offset(valid_height(offset), align));
        window.refresh();
    }

    /// The current positive scroll offset in pixels.
    pub fn scroll_offset(&self) -> Pixels {
        -self.0.borrow().scroll.offset().y
    }

    /// The measured bounds of the scrolling viewport.
    pub fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.0.borrow().scroll.bounds()
    }
}

type RenderRow = Box<dyn Fn(VirtualizerItem<'_>, &mut Window, &mut App) -> AnyElement>;
type LoadMore = Rc<dyn Fn(&mut Window, &mut App)>;

/// A scroll viewport that renders custom rows on demand, based on Gravity UI v8.3.0 Virtualizer.
#[derive(IntoElement)]
pub struct Virtualizer {
    id: SharedString,
    height: Pixels,
    rows: Rc<[VirtualizerRow]>,
    render_row: RenderRow,
    handle: Option<VirtualizerHandle>,
    overscan: usize,
    measure: bool,
    disabled: bool,
    persisted: Vec<Vec<usize>>,
    loading: bool,
    on_load_more: Option<LoadMore>,
}

impl Virtualizer {
    /// Set the viewport height, the row tree, and the renderer for visible and persisted rows.
    pub fn new<E: IntoElement>(
        id: impl Into<SharedString>,
        height: Pixels,
        rows: impl IntoIterator<Item = VirtualizerRow>,
        render_row: impl Fn(VirtualizerItem<'_>, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self::with_shared_rows(id, height, rows.into_iter().collect(), render_row)
    }

    /// Reuse the same row tree across renders where the dataset has not changed.
    pub fn with_shared_rows<E: IntoElement>(
        id: impl Into<SharedString>,
        height: Pixels,
        rows: Rc<[VirtualizerRow]>,
        render_row: impl Fn(VirtualizerItem<'_>, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            height: valid_height(height),
            rows,
            render_row: Box::new(move |item, window, cx| {
                render_row(item, window, cx).into_any_element()
            }),
            handle: None,
            overscan: 0,
            measure: true,
            disabled: false,
            persisted: Vec::new(),
            loading: false,
            on_load_more: None,
        }
    }

    /// Attach a handle for programmatic scrolling.
    pub fn handle(mut self, handle: VirtualizerHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    /// Render this many extra top-level rows at each edge of the viewport.
    pub fn overscan(mut self, overscan: usize) -> Self {
        self.overscan = overscan;
        self
    }

    /// Measure virtualized top-level rows. When false, their estimates position the rows.
    pub fn measure(mut self, measure: bool) -> Self {
        self.measure = measure;
        self
    }

    /// Lay out every row in order using its rendered height, including offscreen rows.
    pub fn disable_virtualization(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Keep the ancestry and row at each index path mounted while outside the viewport.
    pub fn persisted_indexes(mut self, paths: impl IntoIterator<Item = Vec<usize>>) -> Self {
        self.persisted = paths.into_iter().collect();
        self
    }

    /// Whether the caller is fetching a new batch of rows.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Request more items within one viewport of the end. Toggle loading to rearm the callback.
    pub fn on_load_more(mut self, load: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_load_more = Some(Rc::new(load));
        self
    }
}

impl RenderOnce for Virtualizer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.handle.unwrap_or_else(|| {
            window
                .use_keyed_state(ElementId::named_usize(self.id.clone(), 0), cx, |_, _| {
                    VirtualizerHandle::default()
                })
                .read(cx)
                .clone()
        });
        let (focus, _) = crate::styling::keyed_focus_handle(
            ElementId::named_usize(self.id.clone(), 1),
            window,
            cx,
        );
        let mut state = handle.0.borrow_mut();
        let (scroll, scrollbar) = (state.scroll.clone(), state.scrollbar.clone());
        let width = (scroll.bounds().size.width - scrollbar.gutter()).max(Pixels::ZERO);
        if state.width != width && state.width > Pixels::ZERO {
            state.measurements.clear();
            state.flow_heights.clear();
        }
        state.width = width;

        state.update_rows(&self.rows, self.measure && !self.disabled);
        let (model, ready) = if self.disabled {
            VirtualWindow::in_flow(&self.rows, &state.flow_heights)
        } else {
            state.flow_heights.clear();
            (VirtualWindow::new(&self.rows, &state.measurements), true)
        };
        let top = if ready {
            let top = state.resolved_top(&model, self.height, window);
            let max_offset = (model.total - self.height).max(Pixels::ZERO);
            let near_end = max_offset - top < self.height && top != state.offset;
            if state.request_more(
                self.on_load_more.is_some(),
                self.loading,
                near_end,
                max_offset == Pixels::ZERO,
            ) && let Some(load) = self.on_load_more
            {
                window.defer(cx, move |window, cx| load(window, cx));
            }
            state.offset = top;
            top
        } else {
            -scroll.offset().y
        };
        state.changed = false;
        drop(state);

        let mut indices = if self.disabled {
            (0..model.entries.len()).collect()
        } else {
            model.visible_indices(top, self.height, self.overscan)
        };
        if !self.disabled && !self.persisted.is_empty() {
            for path in &self.persisted {
                model.persisted(path, &mut indices);
            }
            indices.sort_unstable();
            indices.dedup();
        }
        let mut sizer = div().relative().w_full().flex_shrink_0();
        if self.disabled {
            let keys: Vec<_> = model
                .entries
                .iter()
                .map(|entry| entry.row.key.clone())
                .collect();
            let state = handle.0.clone();
            sizer = sizer
                .flex()
                .flex_col()
                .on_children_prepainted(move |bounds, window, cx| {
                    let mut state = state.borrow_mut();
                    let sizes = keys
                        .iter()
                        .zip(bounds)
                        .map(|(key, bounds)| (key, valid_height(bounds.size.height)));
                    if state.flow_heights.len() != keys.len()
                        || sizes
                            .clone()
                            .any(|(key, height)| state.flow_heights.get(key) != Some(&height))
                    {
                        state.flow_heights =
                            sizes.map(|(key, height)| (key.clone(), height)).collect();
                        window.defer(cx, |window, _| window.refresh());
                    }
                });
        } else {
            sizer = sizer.h(model.total);
        }
        for index in indices {
            let entry = &model.entries[index];
            let item = VirtualizerItem {
                index: entry.index,
                key: &entry.row.key,
                parent_key: entry.parent,
                depth: entry.depth,
            };
            let mut row = div()
                .id(ElementId::Name(entry.row.key.clone()))
                .when_else(
                    self.disabled,
                    |row| row.relative().w_full().flex_shrink_0(),
                    |row| row.absolute().top(entry.start).left_0().right_0(),
                )
                .child((self.render_row)(item, window, cx));
            if self.measure && !self.disabled && entry.depth == 0 {
                let state = handle.0.clone();
                let index = entry.index;
                let estimate = entry.row.estimate;
                let planned = entry.height;
                row = row.child(
                    canvas(
                        move |bounds, window, cx| {
                            let mut state = state.borrow_mut();
                            let actual = valid_height(bounds.size.height);
                            let sample = &mut state.measurements[index];
                            if actual == Pixels::ZERO
                                && sample.is_some_and(|sample| sample.actual > Pixels::ZERO)
                            {
                                return;
                            }
                            *sample = Some(Measurement { estimate, actual });
                            if actual != planned && !state.changed {
                                state.changed = true;
                                window.defer(cx, |window, _| window.refresh());
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                );
            }
            sizer = sizer.child(row);
        }

        let mouse_state = handle.0.clone();
        let mouse_scroll = scroll.clone();
        let scroll_state = handle.0.clone();
        let key_scroll = scroll.clone();
        let key_focus = focus.clone();
        let key_state = handle.0.clone();
        let direction = direction(cx);
        let rtl = direction.is_rtl();
        let viewport = div()
            .id(ElementId::Name(self.id.clone()))
            .h(self.height)
            .w_full()
            .overflow_y_scroll()
            .when(rtl, |list| list.pl(scrollbar.gutter()))
            .when(!rtl, |list| list.scrollbar_width(scrollbar.gutter()))
            .track_scroll(&scroll)
            .track_focus(&focus.clone().tab_stop(true))
            .on_key_down(move |event, window, cx| {
                let previous = key_scroll.offset();
                scroll_panel_on_key(&key_scroll, event, window, cx);
                if key_focus.is_focused(window) {
                    scroll_focused_viewport(&key_scroll, event, window, cx);
                }
                if key_scroll.offset() != previous {
                    key_state.borrow_mut().cancel_scroll_request();
                }
            })
            .child(sizer);
        let (viewport, capture) = track_scroll_input(viewport, &scroll, ScrollAxes::Vertical);
        let viewport =
            div()
                .id(ElementId::named_usize(self.id, 2))
                .relative()
                .w_full()
                .capture_any_mouse_down(move |event, _, _| {
                    if mouse_scroll.bounds().contains(&event.position) {
                        mouse_state.borrow_mut().cancel_scroll_request();
                    }
                })
                .child(viewport.on_scroll_wheel(move |_, _, _| {
                    scroll_state.borrow_mut().cancel_scroll_request()
                }))
                .child(capture)
                .child(container_scrollbar(
                    scroll,
                    scrollbar,
                    cx.theme(),
                    direction,
                    Axis::Vertical,
                ));
        keyboard_focus_ring(
            viewport,
            &focus,
            cx.theme().color.line_focus,
            px(-2.0),
            window,
            cx,
        )
    }
}

fn scroll_focused_viewport(
    scroll: &ScrollHandle,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let key = &event.keystroke;
    let modifiers = gpui::Modifiers {
        shift: false,
        ..key.modifiers
    };
    if modifiers.modified() {
        return;
    }
    let delta = match key.key.as_str() {
        "up" if !key.modifiers.shift => px(40.0),
        "down" if !key.modifiers.shift => px(-40.0),
        "space" => scroll.bounds().size.height * if key.modifiers.shift { 0.875 } else { -0.875 },
        _ => return,
    };
    let current = scroll.offset();
    let next = (current.y + delta).clamp(-scroll.max_offset().height, Pixels::ZERO);
    if next != current.y {
        scroll.set_offset(point(current.x, next));
        window.refresh();
        window.prevent_default();
        cx.stop_propagation();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loader_added_after_the_first_frame_fills_an_empty_viewport_once() {
        let mut state = State::default();
        assert!(!state.request_more(false, false, false, true));
        assert!(state.request_more(true, false, false, true));
        assert!(!state.request_more(true, false, false, true));
        assert!(!state.request_more(true, true, false, true));
        assert!(state.request_more(true, false, false, true));
        assert!(!state.request_more(true, false, true, false));
        assert!(!state.request_more(false, false, false, true));
        assert!(state.request_more(true, false, false, true));
    }

    #[test]
    fn row_measurements_follow_keys_when_a_dataset_is_reordered() {
        let rows = [
            VirtualizerRow::new("a", px(20.0)),
            VirtualizerRow::new("b", px(32.0)),
        ]
        .into();
        let mut state = State::default();
        state.update_rows(&rows, true);
        state.measurements[0] = Some(Measurement {
            estimate: px(20.0),
            actual: px(21.0),
        });

        let replacement = [
            VirtualizerRow::new("b", px(32.0)),
            VirtualizerRow::new("a", px(20.0)),
            VirtualizerRow::new("c", px(40.0)),
        ]
        .into();
        state.update_rows(&replacement, true);
        assert!(state.measurements[0].is_none());
        assert_eq!(state.measurements[1].unwrap().actual, px(21.0));
        assert!(state.measurements[2].is_none());

        state.update_rows(&replacement, false);
        state.update_rows(&replacement, true);
        assert!(state.measurements.iter().all(Option::is_none));
    }

    #[test]
    fn index_watch_realigns_after_a_quiet_frame_and_stops_on_replacement() {
        let rows = [
            VirtualizerRow::new("before", px(50.0)),
            VirtualizerRow::new("target", px(30.0)),
            VirtualizerRow::new("after", px(100.0)),
        ];
        let model = VirtualWindow::new(&rows, &[]);
        let height = px(60.0);
        let mut watch = IndexWatch::new(&model, 1, VirtualizerAlignment::End).unwrap();
        let top = watch.step(&model, px(0.0), height).unwrap();
        assert_eq!(top, px(20.0));
        assert_eq!(watch.step(&model, top, height), Some(top));
        assert_eq!(watch.step(&model, top, height), Some(top));
        assert!(watch.is_watching());

        let resized = VirtualWindow::new(
            &rows,
            &[
                None,
                Some(Measurement {
                    estimate: px(30.0),
                    actual: px(50.0),
                }),
            ],
        );
        let moved = watch.step(&resized, top, height).unwrap();
        assert!(moved > top);
        for _ in 0..SCROLL_SETTLED_FRAMES {
            assert_eq!(watch.step(&resized, moved, height), Some(moved));
        }
        assert!(!watch.is_watching());

        let replacement = [
            VirtualizerRow::new("before", px(50.0)),
            VirtualizerRow::new("different", px(30.0)),
        ];
        let mut watch = IndexWatch::new(&model, 1, VirtualizerAlignment::End).unwrap();
        assert_eq!(
            watch.step(&VirtualWindow::new(&replacement, &[]), top, height),
            None
        );
    }
}
