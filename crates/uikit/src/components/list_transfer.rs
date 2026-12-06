use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

use gpui::{App, Bounds, FocusHandle, Pixels, Point, SharedString, Window, WindowId};

use super::{ListDropPosition, list_reorder::ReorderState};

/// A controlled drop between two flat Lists in a shared drag group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListTransferEvent {
    pub from_list: SharedString,
    pub to_list: SharedString,
    pub row: SharedString,
    /// The destination row used as the insertion anchor. Empty Lists have no anchor.
    pub target: Option<SharedString>,
    pub position: ListDropPosition,
}

impl ListTransferEvent {
    /// Transfers a row between the two collections if the row and destination anchor are valid.
    /// A missing anchor is only valid for an empty destination.
    pub fn apply<T>(
        &self,
        source: &mut Vec<T>,
        destination: &mut Vec<T>,
        id: impl Fn(&T) -> &str,
    ) -> bool {
        if self.from_list == self.to_list
            || destination.iter().any(|item| id(item) == self.row.as_ref())
        {
            return false;
        }
        let Some(from) = source.iter().position(|item| id(item) == self.row.as_ref()) else {
            return false;
        };
        let offset = match &self.target {
            Some(target) => destination
                .iter()
                .position(|item| id(item) == target.as_ref())
                .map(|index| index + usize::from(self.position == ListDropPosition::After)),
            None => destination.is_empty().then_some(0),
        };
        if let Some(offset) = offset {
            destination.insert(offset, source.remove(from));
            true
        } else {
            false
        }
    }
}

pub(super) type Rows = Rc<[(SharedString, usize)]>;

type Handler = Rc<dyn Fn(ListTransferEvent, &mut Window, &mut App)>;

#[derive(Default)]
pub(super) struct TransferState {
    lists: HashMap<(WindowId, SharedString), Endpoint>,
    active: HashMap<WindowId, Weak<RefCell<ReorderState>>>,
}

impl TransferState {
    pub(super) fn disconnect(&mut self, state: &Rc<RefCell<ReorderState>>) {
        let pointer = Rc::downgrade(state);
        self.lists
            .retain(|_, list| !Weak::ptr_eq(&list.state, &pointer));
        self.active
            .retain(|_, source| !Weak::ptr_eq(source, &pointer));
    }
}

#[derive(Clone)]
pub(super) struct Endpoint {
    pub(super) id: SharedString,
    pub(super) rows: Rows,
    pub(super) area: Rc<Cell<Bounds<Pixels>>>,
    pub(super) state: Weak<RefCell<ReorderState>>,
}

impl Endpoint {
    fn accepts(&self, row: &SharedString) -> bool {
        !self.rows.iter().any(|(id, _)| id == row)
    }

    pub(super) fn event(
        &self,
        from_list: SharedString,
        row: SharedString,
        index: usize,
    ) -> Option<ListTransferEvent> {
        if self.id == from_list || !self.accepts(&row) {
            return None;
        }
        let (target, position) = if let Some((target, _)) = self.rows.get(index) {
            (Some(target.clone()), ListDropPosition::Before)
        } else {
            (
                self.rows.last().map(|(target, _)| target.clone()),
                ListDropPosition::After,
            )
        };
        Some(ListTransferEvent {
            from_list,
            to_list: self.id.clone(),
            row,
            target,
            position,
        })
    }

    pub(super) fn index(&self, event: &ListTransferEvent) -> Option<usize> {
        if !self.accepts(&event.row) {
            return None;
        }
        match &event.target {
            Some(target) => self
                .rows
                .iter()
                .position(|(id, _)| id == target)
                .map(|index| index + usize::from(event.position == ListDropPosition::After)),
            None => self.rows.is_empty().then_some(0),
        }
    }
}

/// Shared drag context for transferring rows between flat Lists in the same window.
/// Keep one group in application state and clone it into each List, using unique List IDs.
#[derive(Clone)]
pub struct ListTransferGroup {
    pub(super) state: Rc<RefCell<TransferState>>,
    on_transfer: Handler,
}

impl ListTransferGroup {
    /// Creates a group with a callback for accepted cross-list drops. The application owns both lists.
    pub fn new(on_transfer: impl Fn(ListTransferEvent, &mut Window, &mut App) + 'static) -> Self {
        Self {
            state: Rc::default(),
            on_transfer: Rc::new(on_transfer),
        }
    }

    pub(super) fn register(&self, window: WindowId, endpoint: Endpoint) {
        let mut state = self.state.borrow_mut();
        state.lists.retain(|_, list| list.state.strong_count() != 0);
        state.active.retain(|_, source| source.strong_count() != 0);
        state.lists.insert((window, endpoint.id.clone()), endpoint);
    }

    pub(super) fn endpoint(&self, window: WindowId, id: &SharedString) -> Option<Endpoint> {
        self.state
            .borrow()
            .lists
            .get(&(window, id.clone()))
            .cloned()
    }

    pub(super) fn set_active(&self, window: WindowId, source: &Rc<RefCell<ReorderState>>) {
        self.state
            .borrow_mut()
            .active
            .insert(window, Rc::downgrade(source));
    }

    pub(super) fn active(&self, window: WindowId) -> Option<Rc<RefCell<ReorderState>>> {
        self.state.borrow().active.get(&window)?.upgrade()
    }

    pub(super) fn adjacent(
        &self,
        window: WindowId,
        from_list: &SharedString,
        row: &SharedString,
        origin: Bounds<Pixels>,
        y: Pixels,
        right: bool,
        viewport: Bounds<Pixels>,
    ) -> Option<Endpoint> {
        let state = self.state.borrow();
        state
            .lists
            .iter()
            .filter(|((owner, id), list)| {
                let bounds = list.area.get();
                let same_window = *owner == window;
                let in_direction = if right {
                    bounds.left() >= origin.right()
                } else {
                    bounds.right() <= origin.left()
                };
                same_window
                    && list.state.strong_count() != 0
                    && bounds.size.width > Pixels::ZERO
                    && bounds.size.height > Pixels::ZERO
                    && bounds.intersects(&viewport)
                    && bounds.bottom() >= origin.top()
                    && origin.bottom() >= bounds.top()
                    && in_direction
                    && (id == from_list || list.accepts(row))
            })
            .min_by_key(|((_, id), list)| {
                let bounds = list.area.get();
                let distance = if right {
                    bounds.left() - origin.right()
                } else {
                    origin.left() - bounds.right()
                };
                let vertical = (bounds.top() - y)
                    .max(y - bounds.bottom())
                    .max(Pixels::ZERO);
                (distance, vertical, id.as_ref())
            })
            .map(|(_, list)| list.clone())
    }

    pub(super) fn commit(&self, event: ListTransferEvent, window: &mut Window, cx: &mut App) {
        let owner = window.window_handle().window_id();
        let Some(source) = self.endpoint(owner, &event.from_list) else {
            return;
        };
        let Some(target) = self.endpoint(owner, &event.to_list) else {
            return;
        };
        if source.state.strong_count() == 0
            || !source.rows.iter().any(|(row, _)| row == &event.row)
            || target.index(&event).is_none()
        {
            return;
        }
        if let Some(state) = target.state.upgrade() {
            state.borrow_mut().pending_focus = Some((event.row.clone(), window.focused(cx)));
            (self.on_transfer)(event, window, cx);
            window.refresh();
        }
    }
}

pub(super) type PendingFocus = Option<(SharedString, Option<FocusHandle>)>;

pub(super) fn nearest_index(endpoint: &Endpoint, point: Point<Pixels>, fallback: usize) -> usize {
    endpoint
        .state
        .upgrade()
        .and_then(|state| {
            let state = state.borrow();
            let area = endpoint.area.get();
            endpoint
                .rows
                .iter()
                .enumerate()
                .filter_map(|(index, (id, _))| {
                    let bounds = state.row_areas.get(id)?;
                    bounds.intersects(&area).then_some((index, bounds))
                })
                .min_by_key(|(_, bounds)| (bounds.center().y - point.y).abs())
                .map(|(index, bounds)| index + usize::from(point.y >= bounds.center().y))
        })
        .unwrap_or(fallback.min(endpoint.rows.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfers_to_empty_or_anchored_destinations_and_leaves_invalid_data_intact() {
        let mut source = vec!["one", "two"];
        let mut destination = vec!["three"];
        let mut event = ListTransferEvent {
            from_list: "source".into(),
            to_list: "destination".into(),
            row: "two".into(),
            target: None,
            position: ListDropPosition::After,
        };
        assert!(!event.apply(&mut source, &mut destination, |id| id));
        assert_eq!(source, ["one", "two"]);
        event.target = Some("three".into());
        assert!(event.apply(&mut source, &mut destination, |id| id));
        assert_eq!(destination, ["three", "two"]);
        assert!(!event.apply(&mut source, &mut destination, |id| id));
        event.row = "one".into();
        event.target = None;
        assert!(event.apply(&mut source, &mut Vec::new(), |id| id));
        assert!(source.is_empty());
    }
}
