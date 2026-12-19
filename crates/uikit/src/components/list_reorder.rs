use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::{Rc, Weak},
    time::Duration,
};

use gpui::{
    App, Bounds, Context, CursorStyle, Div, DragMoveEvent, ElementId, FocusHandle, IntoElement,
    KeyDownEvent, Pixels, Point, Render, ScrollHandle, SharedString, Stateful, Task, Window,
    WindowId, canvas, div, fill, point, prelude::*, px, size,
};

use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyboard_focus_ring};
use crate::theme::{ActiveTheme, Theme, spacing};
use crate::typography::Text;

use super::{
    ListSize, ListTransferEvent, ListTransferGroup,
    list_transfer::{Endpoint, PendingFocus, Rows, TransferState, nearest_index},
};

/// The insertion edge of the target row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ListDropPosition {
    Before,
    After,
}

/// A controlled List reorder request by row ID.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListReorderEvent {
    pub source: SharedString,
    pub target: SharedString,
    pub position: ListDropPosition,
}

impl ListReorderEvent {
    /// Moves the requested item while preserving the order of the other items.
    pub fn apply<T>(&self, items: &mut [T], id: impl Fn(&T) -> &str) -> bool {
        let Some(source) = items
            .iter()
            .position(|item| id(item) == self.source.as_ref())
        else {
            return false;
        };
        let Some(target) = items
            .iter()
            .position(|item| id(item) == self.target.as_ref())
        else {
            return false;
        };
        let Some(destination) = destination(source, target, self.position) else {
            return false;
        };
        if source < destination {
            items[source..=destination].rotate_left(1);
        } else {
            items[destination..=source].rotate_right(1);
        }
        true
    }
}

fn destination(source: usize, target: usize, position: ListDropPosition) -> Option<usize> {
    if source == target {
        return None;
    }
    let insertion =
        target - usize::from(source < target) + usize::from(position == ListDropPosition::After);
    (insertion != source).then_some(insertion)
}

pub(super) type ReorderHandler = Rc<dyn Fn(ListReorderEvent, &mut Window, &mut App)>;

#[derive(Default)]
pub(super) struct ReorderState {
    list: SharedString,
    group: Option<Weak<RefCell<TransferState>>>,
    pub(super) row_areas: HashMap<SharedString, Bounds<Pixels>>,
    pub(super) pending_focus: PendingFocus,
    pointer: Option<SharedString>,
    keyboard: Option<KeyboardDrag>,
    reveal: Option<SharedString>,
    handles: HashMap<SharedString, FocusHandle>,
    scroll_task: Option<Task<()>>,
}

struct KeyboardDrag {
    source: SharedString,
    target: Option<ListReorderEvent>,
    transfer: Option<ListTransferEvent>,
}

struct PointerDrag {
    list: Weak<RefCell<ReorderState>>,
    group: Option<Weak<RefCell<TransferState>>>,
    source: SharedString,
}

pub(super) struct Reorder {
    state: Rc<RefCell<ReorderState>>,
    rows: Rows,
    on_reorder: Option<ReorderHandler>,
    transfer: Option<ListTransferGroup>,
    endpoint: Endpoint,
    window: WindowId,
    scroll: Option<ScrollHandle>,
}

impl Reorder {
    pub(super) fn new(
        state: Rc<RefCell<ReorderState>>,
        id: SharedString,
        rows: Rows,
        on_reorder: Option<ReorderHandler>,
        transfer: Option<ListTransferGroup>,
        scroll: Option<ScrollHandle>,
        window: &Window,
        cx: &App,
    ) -> Self {
        let mut transient = state.borrow_mut();
        let group = transfer.as_ref().map(|group| Rc::downgrade(&group.state));
        if let Some(previous) = transient.group.take()
            && !group
                .as_ref()
                .is_some_and(|group| Weak::ptr_eq(group, &previous))
        {
            if let Some(previous) = previous.upgrade() {
                previous.borrow_mut().disconnect(&state);
            }
            transient.keyboard = None;
            transient.pointer = None;
            transient.pending_focus = None;
        }
        transient.group = group;
        transient.list = id.clone();
        transient.row_areas.clear();
        if let Some((row, _)) = &transient.pending_focus {
            if rows.iter().any(|(id, _)| id == row) {
                transient.reveal = Some(row.clone());
            } else {
                transient.pending_focus = None;
            }
        }
        if !cx.has_active_drag() {
            transient.pointer = None;
            transient.scroll_task = None;
        }
        if transient.keyboard.as_ref().is_some_and(|drag| {
            !transient
                .handles
                .get(&drag.source)
                .is_some_and(|handle| handle.is_focused(window))
                || !rows.iter().any(|(id, _)| id == &drag.source)
        }) {
            transient.keyboard = None;
            transient.reveal = None;
        }
        if !transient.handles.is_empty() {
            let ids: HashSet<_> = rows.iter().map(|(id, _)| id).collect();
            transient.handles.retain(|id, _| ids.contains(id));
        }
        drop(transient);
        let window = window.window_handle().window_id();
        let endpoint = Endpoint {
            area: Rc::new(Cell::new(Bounds::default())),
            id,
            rows: rows.clone(),
            state: Rc::downgrade(&state),
        };
        if let Some(transfer) = &transfer {
            transfer.register(window, endpoint.clone());
        }
        Self {
            state,
            rows,
            on_reorder,
            transfer,
            endpoint,
            scroll,
            window,
        }
    }

    pub(super) fn reveal(&self) -> Option<usize> {
        let id = self.state.borrow_mut().reveal.take()?;
        self.rows
            .iter()
            .find_map(|(row, index)| (row == &id).then_some(*index))
    }

    pub(super) fn lifted(&self, row: &SharedString) -> bool {
        let state = self.state.borrow();
        state.pointer.as_ref() == Some(row)
            || state
                .keyboard
                .as_ref()
                .is_some_and(|drag| &drag.source == row)
    }

    pub(super) fn grip_focused(&self, window: &Window) -> bool {
        self.state
            .borrow()
            .handles
            .values()
            .any(|handle| handle.is_focused(window))
    }

    pub(super) fn row(
        self: &Rc<Self>,
        id: SharedString,
        enabled: bool,
        legacy_style: bool,
        window: &Window,
        cx: &mut App,
    ) -> ReorderRow {
        let focus = enabled.then(|| {
            self.state
                .borrow_mut()
                .handles
                .entry(id.clone())
                .or_insert_with(|| cx.focus_handle())
                .clone()
        });
        let mut state = self.state.borrow_mut();
        if state
            .pending_focus
            .as_ref()
            .is_some_and(|(row, _)| row == &id)
        {
            let (_, previous) = state.pending_focus.take().unwrap();
            if let Some(handle) = focus.clone() {
                window.defer(cx, move |window, cx| {
                    let current = window.focused(cx);
                    if current.is_none() || current == previous {
                        window.focus(&handle, cx);
                    }
                });
            }
        }
        ReorderRow {
            reorder: self.clone(),
            id,
            focus,
            legacy_style,
        }
    }

    pub(super) fn attach_container(
        self: &Rc<Self>,
        mut container: Stateful<Div>,
        min_height: Pixels,
    ) -> Stateful<Div> {
        if self.transfer.is_some() {
            let area = self.endpoint.area.clone();
            let reorder = self.clone();
            container = container.relative().min_h(min_height).child(
                canvas(
                    move |bounds, _, _| area.set(bounds),
                    move |bounds, _, window, cx| {
                        if reorder.rows.is_empty()
                            && (reorder.foreign_keyboard().is_some()
                                || (bounds.contains(&window.mouse_position())
                                    && reorder.foreign_pointer(cx).is_some()))
                        {
                            paint_edge(
                                bounds,
                                ListDropPosition::Before,
                                window,
                                cx.theme().color.line_brand,
                            );
                        }
                    },
                )
                .absolute()
                .inset_0(),
            );
            let reorder = self.clone();
            container = container.on_drop(move |drag: &PointerDrag, window, cx| {
                let point = window.mouse_position();
                if reorder.endpoint.area.get().contains(&point)
                    && reorder.in_viewport(point)
                    && let Some(source) = reorder.drag_source(drag)
                    && !Rc::ptr_eq(&source, &reorder.state)
                    && let Some(event) = reorder.transfer_request(&source, reorder.rows.len())
                {
                    reorder.finish_pointer(source, None, Some(event), window, cx);
                }
            });
        }
        if self.scroll.is_none() {
            return container;
        }
        let reorder = self.clone();
        container.on_drag_move(move |event: &DragMoveEvent<PointerDrag>, window, cx| {
            let drag = event.drag(cx);
            let scroll = reorder.scroll.as_ref().unwrap();
            let source = reorder.drag_source(drag);
            let delta = scroll_delta(scroll.bounds(), event.event.position);
            let mut state = reorder.state.borrow_mut();
            if delta == Pixels::ZERO || source.is_none() {
                state.scroll_task = None;
            } else if state.scroll_task.is_none() {
                let scroll = scroll.clone();
                let source = Rc::downgrade(&source.unwrap());
                let row = drag.source.clone();
                state.scroll_task = Some(window.spawn(cx, async move |cx| {
                    let executor = cx.background_executor().clone();
                    loop {
                        executor.timer(Duration::from_millis(16)).await;
                        let Ok(true) = cx.update(|window, cx| {
                            let Some(source) = source.upgrade() else {
                                return false;
                            };
                            if !cx.has_active_drag()
                                || source.borrow().pointer.as_ref() != Some(&row)
                            {
                                return false;
                            }
                            let delta = scroll_delta(scroll.bounds(), window.mouse_position());
                            let offset = scroll.offset();
                            let next =
                                (offset.y + delta).clamp(-scroll.max_offset().y, Pixels::ZERO);
                            if delta != Pixels::ZERO && next != offset.y {
                                scroll.set_offset(point(offset.x, next));
                                window.refresh();
                            }
                            true
                        }) else {
                            break;
                        };
                    }
                }));
            }
        })
    }

    fn drag_source(&self, drag: &PointerDrag) -> Option<Rc<RefCell<ReorderState>>> {
        let source = drag.list.upgrade()?;
        let matches =
            Rc::ptr_eq(&source, &self.state)
                || self.transfer.as_ref().zip(drag.group.as_ref()).is_some_and(
                    |(group, origin)| Weak::ptr_eq(origin, &Rc::downgrade(&group.state)),
                );
        (matches && source.borrow().pointer.as_ref() == Some(&drag.source)).then_some(source)
    }

    fn foreign_pointer(&self, cx: &App) -> Option<Rc<RefCell<ReorderState>>> {
        if !cx.has_active_drag() {
            return None;
        }
        let source = self.transfer.as_ref()?.active(self.window)?;
        (!Rc::ptr_eq(&source, &self.state) && self.transfer_request(&source, 0).is_some())
            .then_some(source)
    }

    fn foreign_keyboard(&self) -> Option<ListTransferEvent> {
        let source = self.transfer.as_ref()?.active(self.window)?;
        if Rc::ptr_eq(&source, &self.state) {
            return None;
        }
        let state = source.borrow();
        let event = state.keyboard.as_ref()?.transfer.as_ref()?;
        (event.to_list == self.endpoint.id && self.endpoint.index(event).is_some())
            .then(|| event.clone())
    }

    fn transfer_request(
        &self,
        source: &Rc<RefCell<ReorderState>>,
        index: usize,
    ) -> Option<ListTransferEvent> {
        let source = source.borrow();
        self.endpoint
            .event(source.list.clone(), source.pointer.clone()?, index)
    }

    fn finish_pointer(
        &self,
        source: Rc<RefCell<ReorderState>>,
        reorder: Option<ListReorderEvent>,
        transfer: Option<ListTransferEvent>,
        window: &mut Window,
        cx: &mut App,
    ) {
        {
            let mut source = source.borrow_mut();
            source.pointer = None;
            source.scroll_task = None;
        }
        self.state.borrow_mut().scroll_task = None;
        if let Some((event, handler)) = reorder.zip(self.on_reorder.as_ref()) {
            handler(event, window, cx);
        } else if let Some((event, group)) = transfer.zip(self.transfer.as_ref()) {
            group.commit(event, window, cx);
        }
    }

    fn move_transfer(
        &self,
        drag: &mut KeyboardDrag,
        stroke: &str,
        bounds: Bounds<Pixels>,
        window: &Window,
    ) {
        let Some(group) = &self.transfer else {
            return;
        };
        let current = drag
            .transfer
            .as_ref()
            .and_then(|event| group.endpoint(self.window, &event.to_list))
            .unwrap_or_else(|| self.endpoint.clone());
        let target = match stroke {
            "left" | "right" => {
                let origin = current.area.get();
                let y = bounds.center().y;
                let Some(next) = group.adjacent(
                    self.window,
                    &self.endpoint.id,
                    &drag.source,
                    origin,
                    y,
                    stroke == "right",
                    Bounds {
                        origin: Point::default(),
                        size: window.viewport_size(),
                    },
                ) else {
                    return;
                };
                if next.id == self.endpoint.id {
                    drag.transfer = None;
                    drag.target = None;
                    return;
                }
                let from = self
                    .rows
                    .iter()
                    .position(|(row, _)| row == &drag.source)
                    .unwrap_or(0);
                let index = nearest_index(&next, bounds.center(), from);
                Some((next, index))
            }
            "up" | "down" => {
                let Some(index) = drag
                    .transfer
                    .as_ref()
                    .and_then(|event| current.index(event))
                else {
                    return;
                };
                let direction = if stroke == "up" { -1 } else { 1 };
                index
                    .checked_add_signed(direction)
                    .filter(|index| *index <= current.rows.len())
                    .map(|index| (current, index))
            }
            _ => None,
        };
        if let Some((target, index)) = target {
            drag.transfer = target.event(self.endpoint.id.clone(), drag.source.clone(), index);
            if let Some(row) = drag
                .transfer
                .as_ref()
                .and_then(|event| event.target.clone())
                && let Some(state) = target.state.upgrade()
            {
                state.borrow_mut().reveal = Some(row);
            }
        }
    }

    fn move_request(
        &self,
        source: &SharedString,
        target: &SharedString,
        position: ListDropPosition,
    ) -> Option<ListReorderEvent> {
        self.on_reorder.as_ref()?;
        let from = self.rows.iter().position(|(id, _)| id == source)?;
        let to = self.rows.iter().position(|(id, _)| id == target)?;
        destination(from, to, position)?;
        Some(ListReorderEvent {
            source: source.clone(),
            target: target.clone(),
            position,
        })
    }

    fn step_keyboard(&self, drag: &mut KeyboardDrag, direction: isize) -> Option<SharedString> {
        let from = self.rows.iter().position(|(id, _)| id == &drag.source)?;
        let current = drag
            .target
            .as_ref()
            .and_then(|target| {
                let to = self.rows.iter().position(|(id, _)| id == &target.target)?;
                destination(from, to, target.position)
            })
            .unwrap_or(from);
        let next = current
            .checked_add_signed(direction)
            .filter(|index| *index < self.rows.len())?;
        let id = self.rows[next].0.clone();
        drag.target = self.move_request(
            &drag.source,
            &id,
            if next < from {
                ListDropPosition::Before
            } else {
                ListDropPosition::After
            },
        );
        Some(id)
    }

    fn in_viewport(&self, position: Point<Pixels>) -> bool {
        self.scroll
            .as_ref()
            .is_none_or(|scroll| scroll.bounds().contains(&position))
    }
}

#[derive(Clone)]
pub(super) struct ReorderRow {
    reorder: Rc<Reorder>,
    id: SharedString,
    focus: Option<FocusHandle>,
    legacy_style: bool,
}

impl ReorderRow {
    pub(super) fn focus(&self) -> Option<&FocusHandle> {
        self.focus.as_ref()
    }

    pub(super) fn keyboard_lifted(&self) -> bool {
        self.reorder
            .state
            .borrow()
            .keyboard
            .as_ref()
            .is_some_and(|drag| drag.source == self.id)
    }

    pub(super) fn attach(
        &self,
        mut row: Stateful<Div>,
        theme: &Theme,
    ) -> (Stateful<Div>, Rc<Cell<Bounds<Pixels>>>) {
        let bounds = Rc::new(Cell::new(Bounds::default()));
        let record = bounds.clone();
        let (reorder, id) = (self.reorder.clone(), self.id.clone());
        let color = theme.color.line_brand;
        let (prepaint_reorder, prepaint_id) = (reorder.clone(), id.clone());
        row = row.relative().child(
            canvas(
                move |bounds, _, _| {
                    record.set(bounds);
                    if prepaint_reorder.transfer.is_some() {
                        prepaint_reorder
                            .state
                            .borrow_mut()
                            .row_areas
                            .insert(prepaint_id.clone(), bounds);
                    }
                },
                move |bounds, _, window, cx| {
                    let state = reorder.state.borrow();
                    let position = window.mouse_position();
                    let edge = if cx.has_active_drag()
                        && bounds.contains(&position)
                        && reorder.in_viewport(position)
                    {
                        state
                            .pointer
                            .as_ref()
                            .and_then(|source| {
                                reorder
                                    .move_request(source, &id, edge_at(bounds, position))
                                    .map(|target| target.position)
                            })
                            .or_else(|| {
                                reorder
                                    .foreign_pointer(cx)
                                    .map(|_| edge_at(bounds, position))
                            })
                    } else {
                        state
                            .keyboard
                            .as_ref()
                            .filter(|drag| drag.transfer.is_none())
                            .and_then(|drag| drag.target.as_ref())
                            .filter(|target| target.target == id)
                            .map(|target| target.position)
                            .or_else(|| {
                                reorder
                                    .foreign_keyboard()
                                    .filter(|event| event.target.as_ref() == Some(&id))
                                    .map(|event| event.position)
                            })
                    };
                    if let Some(edge) = edge {
                        paint_edge(bounds, edge, window, color);
                    }
                },
            )
            .absolute()
            .inset_0(),
        );
        let (reorder, id) = (self.reorder.clone(), self.id.clone());
        let drop_bounds = bounds.clone();
        row = row.on_drop(move |drag: &PointerDrag, window, cx| {
            let Some(source) = reorder.drag_source(drag) else {
                return;
            };
            let position = window.mouse_position();
            if !reorder.in_viewport(position) {
                return;
            }
            let edge = edge_at(drop_bounds.get(), position);
            let (local, transfer) = if Rc::ptr_eq(&source, &reorder.state) {
                (reorder.move_request(&drag.source, &id, edge), None)
            } else {
                let Some(target) = reorder.rows.iter().position(|(row, _)| row == &id) else {
                    return;
                };
                (
                    None,
                    reorder.transfer_request(
                        &source,
                        target + usize::from(edge == ListDropPosition::After),
                    ),
                )
            };
            reorder.finish_pointer(source, local, transfer, window, cx);
        });
        (row, bounds)
    }

    pub(super) fn grip(
        self,
        metrics: ListSize,
        control_size: Pixels,
        title: SharedString,
        bounds: Rc<Cell<Bounds<Pixels>>>,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let mut grip = h_flex()
            .id(ElementId::Name("reorder-grip".into()))
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .size(control_size)
            .rounded(theme.radius.xs)
            .child(Icon::new(IconName::Grip).size(px(12.0)));
        if self.legacy_style || self.focus.is_none() {
            grip = grip.text_color(theme.color.text_hint);
        }
        let Some(focus) = self.focus else {
            return grip;
        };
        let focused = focus.is_focused(window);
        let focus = focus.tab_stop(focused);
        let drag = PointerDrag {
            list: Rc::downgrade(&self.reorder.state),
            group: self
                .reorder
                .transfer
                .as_ref()
                .map(|group| Rc::downgrade(&group.state)),
            source: self.id.clone(),
        };
        let reorder = self.reorder.clone();
        let pointer_focus = focus.clone();
        let preview_bounds = bounds.clone();
        grip = keyboard_focus_ring(
            grip.cursor(CursorStyle::OpenHand).track_focus(&focus),
            &focus,
            theme.color.line_focus,
            px(0.0),
            window,
            cx,
        )
        .on_click(|_, _, cx| cx.stop_propagation())
        .on_drag(drag, move |drag, _, window, cx| {
            {
                let mut state = reorder.state.borrow_mut();
                state.keyboard = None;
                state.pointer = Some(drag.source.clone());
            }
            if let Some(group) = &reorder.transfer {
                group.set_active(reorder.window, &reorder.state);
            }
            window.focus(&pointer_focus, cx);
            let model = DragPreview {
                state: Rc::downgrade(&reorder.state),
                title: title.clone(),
                width: preview_bounds.get().size.width,
                size: metrics,
            };
            cx.new(|_| model)
        });
        let id = self.id;
        let reorder = self.reorder;
        grip.on_key_down(move |event: &KeyDownEvent, window, cx| {
            let stroke = &event.keystroke;
            if !focus.is_focused(window) || stroke.modifiers.modified() {
                return;
            }
            let mut state = reorder.state.borrow_mut();
            let lifted = state
                .keyboard
                .as_ref()
                .is_some_and(|drag| drag.source == id);
            let mut commit = None;
            let mut transfer = None;
            match stroke.key.as_str() {
                "space" if !event.is_held && state.pointer.is_none() => {
                    if lifted {
                        (commit, transfer) = state
                            .keyboard
                            .take()
                            .map(|drag| (drag.target, drag.transfer))
                            .unwrap_or_default();
                        state.reveal = Some(id.clone());
                    } else {
                        state.keyboard = Some(KeyboardDrag {
                            source: id.clone(),
                            target: None,
                            transfer: None,
                        });
                        if let Some(group) = &reorder.transfer {
                            group.set_active(reorder.window, &reorder.state);
                        }
                    }
                }
                "space" if lifted => {}
                "left" | "right" if lifted && reorder.transfer.is_some() => {
                    reorder.move_transfer(
                        state.keyboard.as_mut().unwrap(),
                        &stroke.key,
                        bounds.get(),
                        window,
                    );
                }
                "up" | "down" if lifted => {
                    if state
                        .keyboard
                        .as_ref()
                        .is_some_and(|drag| drag.transfer.is_some())
                    {
                        reorder.move_transfer(
                            state.keyboard.as_mut().unwrap(),
                            &stroke.key,
                            bounds.get(),
                            window,
                        );
                    } else if reorder.on_reorder.is_some() {
                        let direction = if stroke.key == "up" { -1 } else { 1 };
                        if let Some(target) =
                            reorder.step_keyboard(state.keyboard.as_mut().unwrap(), direction)
                        {
                            state.reveal = Some(target);
                        }
                    }
                }
                "escape" if lifted || state.pointer.as_ref() == Some(&id) => {
                    state.keyboard = None;
                    state.pointer = None;
                    state.scroll_task = None;
                    state.reveal = Some(id.clone());
                }
                _ => return,
            }
            drop(state);
            window.prevent_default();
            cx.stop_propagation();
            if let Some((event, group)) = transfer.zip(reorder.transfer.as_ref()) {
                group.commit(event, window, cx);
            } else if let Some((event, handler)) = commit.zip(reorder.on_reorder.as_ref()) {
                handler(event, window, cx);
            }
            window.refresh();
        })
    }
}

fn paint_edge(
    bounds: Bounds<Pixels>,
    edge: ListDropPosition,
    window: &mut Window,
    color: impl Into<gpui::Background>,
) {
    let y = match edge {
        ListDropPosition::Before => bounds.top(),
        ListDropPosition::After => bounds.bottom() - spacing::HALF,
    };
    window.paint_quad(
        fill(
            Bounds {
                origin: point(bounds.left(), y),
                size: size(bounds.size.width, spacing::HALF),
            },
            color,
        )
        .corner_radii(px(1.0)),
    );
}

fn edge_at(bounds: Bounds<Pixels>, position: Point<Pixels>) -> ListDropPosition {
    if position.y < bounds.center().y {
        ListDropPosition::Before
    } else {
        ListDropPosition::After
    }
}

fn scroll_delta(bounds: Bounds<Pixels>, position: Point<Pixels>) -> Pixels {
    if !bounds.contains(&position) {
        return Pixels::ZERO;
    }
    let distance = (bounds.size.height * 0.25).min(spacing::X6);
    let y = position.y;
    if y < bounds.top() + distance {
        (bounds.top() + distance - y) * 0.4
    } else if y > bounds.bottom() - distance {
        (bounds.bottom() - distance - y) * 0.4
    } else {
        Pixels::ZERO
    }
}

struct DragPreview {
    state: Weak<RefCell<ReorderState>>,
    title: SharedString,
    width: Pixels,
    size: ListSize,
}

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let visible = self
            .state
            .upgrade()
            .is_some_and(|state| state.borrow().pointer.is_some());
        div().when(visible, |view| {
            view.child(
                h_flex()
                    .w(self.width)
                    .h(self.size.min_height())
                    .items_center()
                    .gap(self.size.controls_gap())
                    .px(self.size.padding_inline())
                    .rounded(self.size.radius(theme))
                    .bg(theme.color.base_float)
                    .shadow(theme.shadows.float.clone())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(self.size.controls_size())
                            .child(Icon::new(IconName::Grip).size(px(12.0))),
                    )
                    .child(Text::new(self.title.clone()).variant(self.size.text_variant())),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_other_rows_in_order_and_detects_noops() {
        let mut rows = ["one", "two", "three", "four"];
        let mut event = ListReorderEvent {
            source: "two".into(),
            target: "three".into(),
            position: ListDropPosition::Before,
        };
        assert!(!event.apply(&mut rows, |item| item));
        event.position = ListDropPosition::After;
        assert!(event.apply(&mut rows, |item| item));
        assert_eq!(rows, ["one", "three", "two", "four"]);
        event.target = "one".into();
        event.position = ListDropPosition::Before;
        assert!(event.apply(&mut rows, |item| item));
        assert_eq!(rows, ["two", "one", "three", "four"]);
    }
}
