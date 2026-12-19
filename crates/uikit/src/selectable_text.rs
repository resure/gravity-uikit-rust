use std::{
    cell::RefCell,
    collections::HashMap,
    ops::Range,
    rc::{Rc, Weak},
};

use gpui::{
    AnyElement, App, BorderStyle, Bounds, ClickEvent, ClipboardItem, Corners, CursorStyle,
    DispatchPhase, Element, ElementId, Entity, FocusHandle, Global, GlobalElementId, Hitbox,
    HitboxBehavior, Hsla, InspectorElementId, InteractiveElement, IntoElement, KeyDownEvent,
    KeyboardButton, LayoutId, Modifiers, MouseButton, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, StatefulInteractiveElement, Styled,
    StyledText, TextAlign, WhiteSpace, Window, WindowId, div, fill, point, px, quad, size,
};

const SELECTION_DRAG_THRESHOLD: f64 = 3.0;

use crate::{
    components::text_input::{
        DirectionalCluster, next_boundary, next_word_boundary, previous_boundary,
        previous_word_boundary, shaped_clusters, word_range_at,
    },
    styling::{keyboard_focus_visible, pointer_focus},
    theme::{ActiveTheme, direction},
};

#[derive(Default)]
struct SelectionDisabled(bool);

impl Global for SelectionDisabled {}

pub(crate) fn selection_enabled(cx: &App) -> bool {
    !cx.try_global::<SelectionDisabled>()
        .is_some_and(|scope| scope.0)
}

fn disable_selection<R>(cx: &mut App, f: impl FnOnce(&mut App) -> R) -> R {
    let previous = std::mem::replace(&mut cx.default_global::<SelectionDisabled>().0, true);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(cx)));
    cx.global_mut::<SelectionDisabled>().0 = previous;
    result.unwrap_or_else(|error| std::panic::resume_unwind(error))
}

pub(crate) fn without_text_selection(child: impl IntoElement) -> impl IntoElement {
    WithoutSelection(child.into_any_element())
}

struct WithoutSelection(AnyElement);

impl Element for WithoutSelection {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (
            disable_selection(cx, |cx| self.0.request_layout(window, cx)),
            (),
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        disable_selection(cx, |cx| self.0.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        disable_selection(cx, |cx| self.0.paint(window, cx));
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Owner {
    Named(Vec<ElementId>, SharedString),
    Anonymous(Bounds<Pixels>, SharedString),
}

fn unscrolled_bounds(mut bounds: Bounds<Pixels>, window: &Window) -> Bounds<Pixels> {
    bounds.origin -= window.pixel_snap_point(window.element_offset());
    bounds
}

impl Owner {
    fn matches_element(&self, id: Option<&GlobalElementId>, bounds: Bounds<Pixels>) -> bool {
        match (self, id) {
            (Self::Named(path, _), Some(id)) => path.as_slice() == &id[..],
            (Self::Anonymous(owner_bounds, _), None) => *owner_bounds == bounds,
            _ => false,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum SelectionUnit {
    Character,
    Word,
    Paragraph,
}

impl SelectionUnit {
    pub(crate) fn from_click_count(count: usize) -> Self {
        match count {
            0 | 1 => Self::Character,
            2 => Self::Word,
            _ => Self::Paragraph,
        }
    }

    fn range(self, geometry: &Geometry, position: Point<Pixels>) -> Range<usize> {
        let hit = || {
            geometry
                .hit(position)
                .map_or_else(|| geometry.index(position), |hit| hit.start)
        };
        let offset = match self {
            Self::Character => geometry.index(position),
            _ => hit(),
        };
        self.range_at(&geometry.text, offset)
    }

    pub(crate) fn range_at(self, text: &str, offset: usize) -> Range<usize> {
        match self {
            Self::Character => offset..offset,
            Self::Word => word_range_at(text, offset),
            Self::Paragraph => paragraph_range_at(text, offset),
        }
    }
}

fn paragraph_range_at(text: &str, offset: usize) -> Range<usize> {
    let start = text[..offset].rfind('\n').map_or(0, |newline| newline + 1);
    let end = text[offset..]
        .find('\n')
        .map_or(text.len(), |newline| offset + newline + 1);
    start..end
}

pub(crate) fn selection_endpoints(initial: &Range<usize>, target: Range<usize>) -> (usize, usize) {
    if target.start < initial.start {
        (initial.end, target.start)
    } else {
        (initial.start, initial.end.max(target.end))
    }
}

struct Gesture {
    owner: Owner,
    unit: SelectionUnit,
    initial: Range<usize>,
    anchor: usize,
    end: usize,
    vertical_goal: Option<(usize, Pixels)>,
    reveal_end: bool,
    press: Point<Pixels>,
    held: bool,
    drag_position: Option<Point<Pixels>>,
    selected: bool,
    pressed_link: Option<usize>,
}

impl Gesture {
    fn extend(&mut self, target: Range<usize>) -> bool {
        let (anchor, end) = selection_endpoints(&self.initial, target);
        if (self.anchor, self.end) == (anchor, end) {
            return false;
        }
        self.vertical_goal = None;
        self.anchor = anchor;
        self.end = end;
        self.selected = true;
        true
    }
}

struct WindowSelection {
    active: Option<Gesture>,
    focus: FocusHandle,
}

#[derive(Default)]
struct WindowSelections(HashMap<WindowId, Weak<RefCell<WindowSelection>>>);

impl Global for WindowSelections {}

fn existing_window_selection(window: &Window, cx: &App) -> Option<Rc<RefCell<WindowSelection>>> {
    let id = window.window_handle().window_id();
    cx.try_global::<WindowSelections>()
        .and_then(|states| states.0.get(&id))
        .and_then(Weak::upgrade)
}

pub(crate) fn is_link_activation(event: &ClickEvent, window: &Window, cx: &App) -> bool {
    match event {
        ClickEvent::Mouse(event) => {
            let press = event.down.position;
            (event.up.position - press).magnitude() < SELECTION_DRAG_THRESHOLD
                && !existing_window_selection(window, cx).is_some_and(|state| {
                    state
                        .borrow()
                        .active
                        .as_ref()
                        .is_some_and(|gesture| gesture.selected && gesture.press == press)
                })
        }
        ClickEvent::Keyboard(event) => event.button != KeyboardButton::Space,
        ClickEvent::Touch(_) => true,
    }
}

fn window_selection(window: &Window, cx: &mut App) -> Rc<RefCell<WindowSelection>> {
    if let Some(state) = existing_window_selection(window, cx) {
        return state;
    }
    let state = Rc::new(RefCell::new(WindowSelection {
        active: None,
        focus: cx.focus_handle(),
    }));
    let states = &mut cx.default_global::<WindowSelections>().0;
    states.retain(|_, state| state.strong_count() > 0);
    states.insert(window.window_handle().window_id(), Rc::downgrade(&state));
    state
}

struct Row {
    bounds: Bounds<Pixels>,
    cells: Vec<DirectionalCluster>,
}

pub(crate) struct Geometry {
    text: SharedString,
    rows: Vec<Row>,
}

impl Geometry {
    pub(crate) fn new(text: SharedString) -> Self {
        Self {
            text,
            rows: Vec::new(),
        }
    }

    pub(crate) fn push_wrapped(
        &mut self,
        line: &gpui::WrappedLineLayout,
        text: &str,
        source: Range<usize>,
        area: Bounds<Pixels>,
        line_height: Pixels,
        align: TextAlign,
        rtl: bool,
    ) {
        let layout = &line.unwrapped_layout;
        let spans = shaped_clusters(text, &layout.runs, layout.width, 0, rtl);
        let mut start = Pixels::ZERO;
        let endings = line
            .wrap_boundaries()
            .iter()
            .map(|at| {
                let glyph = &layout.runs[at.run_ix].glyphs[at.glyph_ix];
                glyph.position.x
            })
            .chain([layout.width]);
        for (row, end) in endings.enumerate() {
            let free = area.size.width - (end - start);
            let offset = area.left()
                + match align {
                    TextAlign::Left => Pixels::ZERO,
                    TextAlign::Center => free / 2.0,
                    TextAlign::Right => free,
                };
            self.push_row(
                &spans,
                &source,
                offset - start,
                offset..offset + (end - start),
                area.top() + row as f32 * line_height,
                line_height,
            );
            start = end;
        }
    }

    pub(crate) fn push_shaped(
        &mut self,
        line: &gpui::ShapedLine,
        prefix: usize,
        source: Range<usize>,
        origin: Point<Pixels>,
        clip: Range<Pixels>,
        line_height: Pixels,
        rtl: bool,
    ) {
        let spans = shaped_clusters(&line.text, &line.runs, line.width, prefix, rtl);
        self.push_row(&spans, &source, origin.x, clip, origin.y, line_height);
    }

    fn push_row(
        &mut self,
        spans: &[DirectionalCluster],
        source: &Range<usize>,
        x: Pixels,
        clip: Range<Pixels>,
        top: Pixels,
        height: Pixels,
    ) {
        let cells = spans
            .iter()
            .filter_map(|span| {
                let left = (span.left + x).max(clip.start);
                let right = (span.right + x).min(clip.end);
                let start = source.start + span.range.start;
                let end = (source.start + span.range.end).min(source.end);
                (left < right && start < end).then_some(DirectionalCluster {
                    range: start..end,
                    left,
                    right,
                    rtl: span.rtl,
                })
            })
            .collect::<Vec<_>>();
        if let (Some(first), Some(last)) = (cells.first(), cells.last()) {
            self.rows.push(Row {
                bounds: Bounds::new(
                    point(first.left, top),
                    size(last.right - first.left, height),
                ),
                cells,
            });
        }
    }

    fn index(&self, at: Point<Pixels>) -> usize {
        if at.y < self.rows[0].bounds.top() {
            return 0;
        }
        let row = self
            .rows
            .partition_point(|line| line.bounds.bottom() < at.y);
        let Some(row) = self.rows.get(row) else {
            return self.text.len();
        };
        let index = row.cells.partition_point(|cell| cell.right < at.x);
        let cell = &row.cells[index.min(row.cells.len() - 1)];
        let left = at.x <= cell.left + (cell.right - cell.left) / 2.0;
        if left != cell.rtl {
            cell.range.start
        } else {
            cell.range.end
        }
    }

    fn endpoint(&self, active: &Gesture) -> Option<(usize, Pixels)> {
        let caret = |row: &Row| {
            row.cells.iter().find_map(|cell| {
                if cell.range.end == active.end {
                    Some(if cell.rtl { cell.left } else { cell.right })
                } else if cell.range.start == active.end {
                    Some(if cell.rtl { cell.right } else { cell.left })
                } else {
                    None
                }
            })
        };
        active
            .vertical_goal
            .and_then(|(index, _)| self.rows.get(index).and_then(caret).map(|x| (index, x)))
            .or_else(|| {
                self.rows
                    .iter()
                    .enumerate()
                    .find_map(|(index, row)| caret(row).map(|x| (index, x)))
            })
    }

    fn extend_to_edge(&self, active: &mut Gesture, key: &str, rtl: bool) {
        let previous = active.end;
        if matches!(key, "up" | "down") {
            active.vertical_goal = None;
            active.end = if key == "up" { 0 } else { self.text.len() };
        } else if let Some((index, _)) = self.endpoint(active) {
            let bounds = self.rows[index].bounds;
            let right = match key {
                "home" => rtl,
                "end" => !rtl,
                _ => key == "right",
            };
            let x = if right { bounds.right() } else { bounds.left() };
            active.end = self.index(point(x, bounds.center().y));
            active.vertical_goal = Some((index, x));
        }
        active.reveal_end |= previous != active.end;
    }

    fn extend_vertical(&self, active: &mut Gesture, down: bool) {
        let current = self
            .endpoint(active)
            .map(|(index, x)| (index, active.vertical_goal.map_or(x, |(_, goal)| goal)));
        let target = current.and_then(|(index, x)| {
            let next = if down {
                index + 1
            } else {
                index.checked_sub(1)?
            };
            self.rows.get(next).map(|row| (next, x, row))
        });
        if let Some((index, x, row)) = target {
            active.end = self.index(point(x, row.bounds.center().y));
            active.vertical_goal = Some((index, x));
        } else {
            active.end = if down { self.text.len() } else { 0 };
            active.vertical_goal = None;
        }
    }

    fn hit(&self, at: Point<Pixels>) -> Option<&Range<usize>> {
        self.rows
            .iter()
            .find(|row| row.bounds.contains(&at))?
            .cells
            .iter()
            .find(|cell| cell.left <= at.x && at.x < cell.right)
            .map(|cell| &cell.range)
    }

    fn visit_bands(&self, range: &Range<usize>, mut visit: impl FnMut(Bounds<Pixels>)) {
        if range.is_empty() {
            return;
        }
        for row in &self.rows {
            let mut visit_band = |band: Range<Pixels>| {
                visit(Bounds::new(
                    point(band.start, row.bounds.top()),
                    size(band.end - band.start, row.bounds.size.height),
                ));
            };
            let mut band: Option<Range<Pixels>> = None;
            for cell in &row.cells {
                if range.start < cell.range.end && cell.range.start < range.end {
                    if let Some(active) = band.as_mut() {
                        active.end = cell.right;
                    } else {
                        band = Some(cell.left..cell.right);
                    }
                } else if let Some(band) = band.take() {
                    visit_band(band);
                }
            }
            if let Some(band) = band {
                visit_band(band);
            }
        }
    }
}

type LinkAction = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(Default)]
pub(crate) struct LinkHover {
    pub(crate) index: Option<usize>,
    pointer_inside: bool,
}

fn update_link_hover(hover: &Entity<LinkHover>, index: Option<usize>, inside: bool, cx: &mut App) {
    hover.update(cx, |hover, cx| {
        hover.pointer_inside = inside;
        if hover.index != index {
            hover.index = index;
            cx.notify();
        }
    });
}

struct Links {
    ranges: Vec<(usize, Range<usize>)>,
    activate: LinkAction,
    hover: Option<Entity<LinkHover>>,
}

#[derive(Default)]
struct LinkHandles {
    handles: Vec<FocusHandle>,
    focused: Option<usize>,
}

struct LinkStop {
    index: usize,
    range: Range<usize>,
    handle: FocusHandle,
}

#[derive(Clone)]
struct LinkFocus {
    stops: Rc<[LinkStop]>,
    activate: LinkAction,
    hover: Option<Entity<LinkHover>>,
}

impl LinkFocus {
    fn at(&self, geometry: &Geometry, position: Point<Pixels>) -> Option<&LinkStop> {
        let glyph = geometry.hit(position)?;
        self.stops
            .iter()
            .find(|link| link.range.start < glyph.end && glyph.start < link.range.end)
    }
}

pub(crate) struct LinkNodes {
    focus: LinkFocus,
    nodes: Vec<AnyElement>,
}

impl LinkNodes {
    fn prepaint(
        id: &GlobalElementId,
        links: &Links,
        geometry: &Geometry,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let (handles, newly_focused) =
            window.with_element_state(id, |state: Option<LinkHandles>, window| {
                let mut state = state.unwrap_or_default();
                state
                    .handles
                    .resize_with(links.ranges.len(), || cx.focus_handle().tab_stop(true));
                let focused = state
                    .handles
                    .iter()
                    .position(|handle| handle.is_focused(window));
                let newly_focused = focused.filter(|_| focused != state.focused);
                state.focused = focused;
                ((state.handles.clone(), newly_focused), state)
            });

        let mut stops = Vec::new();
        let mut nodes = Vec::new();
        for (slot, ((index, range), handle)) in links.ranges.iter().zip(handles).enumerate() {
            if range.is_empty() || geometry.text.get(range.clone()).is_none() {
                continue;
            }
            let mut area: Option<Bounds<Pixels>> = None;
            geometry.visit_bands(range, |band| {
                area = Some(area.map_or(band, |area| area.union(&band)));
            });
            let Some(area) = area else {
                continue;
            };
            let activate = links.activate.clone();
            let index = *index;
            let mut node = div()
                .id(("inline-link", slot))
                .role(gpui::Role::Link)
                .aria_label(geometry.text[range.clone()].to_owned())
                .on_a11y_action(gpui::accesskit::Action::Click, move |_, window, cx| {
                    activate(index, window, cx);
                })
                .w(area.size.width)
                .h(area.size.height)
                .key_context(crate::components::link::LINK_CONTEXT)
                .track_focus(&handle)
                .into_any_element();
            node.prepaint_as_root(area.origin, area.size.into(), window, cx);
            if newly_focused == Some(slot) && keyboard_focus_visible(&handle, window, cx) {
                window.request_autoscroll(area);
            }
            nodes.push(node);
            stops.push(LinkStop {
                index,
                range: range.clone(),
                handle,
            });
        }

        Self {
            focus: LinkFocus {
                stops: stops.into(),
                activate: links.activate.clone(),
                hover: links.hover.clone(),
            },
            nodes,
        }
    }

    fn paint_focus(&self, geometry: &Geometry, window: &mut Window, cx: &mut App) {
        let focus = self.focus.clone();
        window.on_key_event(move |event: &KeyDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble
                || event.keystroke.key != "enter"
                || event.keystroke.modifiers.modified()
                || event.is_held
                || window.default_prevented()
            {
                return;
            }
            if let Some(link) = focus
                .stops
                .iter()
                .find(|link| link.handle.is_focused(window))
            {
                window.prevent_default();
                cx.stop_propagation();
                (focus.activate)(link.index, window, cx);
            }
        });

        if let Some(link) = self
            .focus
            .stops
            .iter()
            .find(|link| keyboard_focus_visible(&link.handle, window, cx))
        {
            let color = cx.theme().color.line_focus;
            geometry.visit_bands(&link.range, |band| {
                window.paint_quad(quad(
                    band.dilate(px(2.0)),
                    Corners::all(px(3.0)),
                    Hsla::transparent_black(),
                    px(2.0),
                    color,
                    BorderStyle::Solid,
                ));
            });
        }
    }
}

pub(crate) struct SelectionPaint {
    owner: Owner,
    state: Rc<RefCell<WindowSelection>>,
    hitboxes: Rc<Vec<Hitbox>>,
    geometry: Rc<Geometry>,
}

impl SelectionPaint {
    pub(crate) fn prepaint(
        id: Option<&GlobalElementId>,
        bounds: Bounds<Pixels>,
        geometry: Geometry,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Self> {
        if geometry.rows.is_empty() || !selection_enabled(cx) {
            return None;
        }
        let owner = if let Some(id) = id {
            Owner::Named(id.iter().cloned().collect(), geometry.text.clone())
        } else {
            Owner::Anonymous(unscrolled_bounds(bounds, window), geometry.text.clone())
        };
        let state = window_selection(window, cx);
        {
            let mut selection = state.borrow_mut();
            if let Some(active) = selection
                .active
                .as_mut()
                .filter(|active| active.owner == owner && active.selected)
            {
                if let Some(position) = active.drag_position {
                    active.extend(active.unit.range(&geometry, position));
                    let clip = window.content_mask().bounds;
                    if !clip.contains(&position) {
                        let step = geometry.rows[0].bounds.size.height;
                        let target = point(
                            position
                                .x
                                .clamp(clip.left() - step, clip.right() + step)
                                .clamp(bounds.left(), bounds.right()),
                            position
                                .y
                                .clamp(clip.top() - step, clip.bottom() + step)
                                .clamp(bounds.top(), bounds.bottom()),
                        );
                        window.request_autoscroll(Bounds::new(target, size(px(1.), px(1.))));
                    }
                }
                if std::mem::take(&mut active.reveal_end)
                    && let Some((index, x)) = geometry.endpoint(active)
                {
                    let row = geometry.rows[index].bounds;
                    window.request_autoscroll(Bounds::new(
                        point(x, row.top()),
                        size(px(1.), row.size.height),
                    ));
                }
                window.set_focus_handle(&selection.focus, cx);
            }
        }
        let hitboxes = geometry
            .rows
            .iter()
            .map(|row| window.insert_hitbox(row.bounds, HitboxBehavior::Normal))
            .collect();
        Some(Self {
            owner,
            state,
            hitboxes: Rc::new(hitboxes),
            geometry: Rc::new(geometry),
        })
    }

    pub(crate) fn paint(&self, window: &mut Window, cx: &mut App) {
        self.paint_with_links(None, window, cx);
    }

    fn paint_with_links(&self, links: Option<&LinkFocus>, window: &mut Window, cx: &mut App) {
        let copy_focus = if let Some(active) = self
            .state
            .borrow()
            .active
            .as_ref()
            .filter(|active| active.owner == self.owner)
        {
            let color = cx.theme().color.base_selection;
            self.geometry.visit_bands(&selected_range(active), |band| {
                window.paint_quad(fill(band, color));
            });
            active.selected.then(|| self.state.borrow().focus.clone())
        } else {
            None
        };
        for hitbox in self.hitboxes.iter() {
            window.set_cursor_style(CursorStyle::IBeam, hitbox);
        }

        if let Some(links) = links {
            self.track_link_hover(links, window, cx);
        }

        let (owner, state, boxes, geometry) = (
            self.owner.clone(),
            self.state.clone(),
            self.hitboxes.clone(),
            self.geometry.clone(),
        );
        let press_links = links.cloned();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if event.button != MouseButton::Left {
                return;
            }
            let hovered = boxes.iter().any(|hitbox| hitbox.is_hovered(window));
            let mut selection = state.borrow_mut();
            if phase == DispatchPhase::Capture
                && !hovered
                && selection
                    .active
                    .as_ref()
                    .is_some_and(|active| active.owner == owner)
            {
                selection.active = None;
                window.refresh();
            }
            if phase == DispatchPhase::Bubble
                && hovered
                && (press_links.is_none() || !window.default_prevented())
            {
                let shift_click = event.modifiers
                    == Modifiers {
                        shift: true,
                        ..Modifiers::default()
                    };
                let existing_anchor = selection
                    .active
                    .as_ref()
                    .filter(|active| shift_click && active.owner == owner)
                    .map(|active| active.anchor);
                let (unit, initial, end) = if let Some(anchor) = existing_anchor {
                    (
                        SelectionUnit::Character,
                        anchor..anchor,
                        geometry.index(event.position),
                    )
                } else {
                    let unit = SelectionUnit::from_click_count(event.click_count);
                    let initial = unit.range(&geometry, event.position);
                    let end = initial.end;
                    (unit, initial, end)
                };
                let selected = existing_anchor.is_some() || !initial.is_empty();
                let focus = selection.focus.clone();
                let link = press_links
                    .as_ref()
                    .and_then(|links| links.at(&geometry, event.position));
                selection.active = Some(Gesture {
                    owner: owner.clone(),
                    unit,
                    anchor: initial.start,
                    end,
                    initial,
                    vertical_goal: None,
                    reveal_end: false,
                    press: event.position,
                    held: true,
                    drag_position: None,
                    selected,
                    pressed_link: link.filter(|_| !selected).map(|link| link.index),
                });
                drop(selection);
                if selected {
                    window.focus(&focus, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if let Some(link) = link {
                    pointer_focus(window, cx);
                    window.focus(&link.handle, cx);
                    window.prevent_default();
                }
                window.refresh();
            }
        });

        let (owner, state, geometry) = (
            self.owner.clone(),
            self.state.clone(),
            self.geometry.clone(),
        );
        let clip = window.content_mask().bounds;
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || event.pressed_button != Some(MouseButton::Left) {
                return;
            }
            let mut selection = state.borrow_mut();
            let focus = selection.focus.clone();
            let Some(active) = selection
                .active
                .as_mut()
                .filter(|active| active.owner == owner && active.held)
            else {
                return;
            };
            if !active.selected
                && (event.position - active.press).magnitude() < SELECTION_DRAG_THRESHOLD
            {
                return;
            }
            active.pressed_link = None;
            let was_selected = active.selected;
            let moved = active.drag_position.replace(event.position) != Some(event.position);
            if active.extend(active.unit.range(&geometry, event.position)) {
                if !was_selected && !clip.contains(&event.position) {
                    // The scroll parent sees the new selection focus in the next dispatch tree.
                    window.on_next_frame(|window, _| window.refresh());
                }
                window.focus(&focus, cx);
                window.refresh();
            } else if moved && active.selected && !clip.contains(&event.position) {
                window.refresh();
            }
            if active.selected {
                cx.stop_propagation();
            }
        });

        let (owner, state, boxes, geometry, release_links) = (
            self.owner.clone(),
            self.state.clone(),
            self.hitboxes.clone(),
            self.geometry.clone(),
            links.cloned(),
        );
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                return;
            }
            let mut selection = state.borrow_mut();
            let Some(active) = selection
                .active
                .as_mut()
                .filter(|active| active.owner == owner && active.held)
            else {
                return;
            };
            active.held = false;
            active.drag_position = None;
            let pressed_link = active.pressed_link.take();
            let selected = active.selected;
            let click = (event.position - active.press).magnitude() < SELECTION_DRAG_THRESHOLD;
            drop(selection);
            if selected {
                window.prevent_default();
                cx.stop_propagation();
            } else if click
                && !window.default_prevented()
                && boxes.iter().any(|hitbox| hitbox.is_hovered(window))
                && let Some(links) = &release_links
                && let Some(link) = links.at(&geometry, event.position)
                && pressed_link == Some(link.index)
            {
                window.prevent_default();
                cx.stop_propagation();
                (links.activate)(link.index, window, cx);
            }
        });

        let Some(copy_focus) = copy_focus else {
            return;
        };
        let rtl = direction(cx).is_rtl();
        let geometry = self.geometry.clone();
        let (owner, state, text) = (
            self.owner.clone(),
            self.state.clone(),
            self.geometry.text.clone(),
        );
        window.on_key_event(move |event: &KeyDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !copy_focus.is_focused(window) {
                return;
            }
            let stroke = &event.keystroke;
            let mut selection = state.borrow_mut();
            let Some(active) = selection
                .active
                .as_mut()
                .filter(|active| active.owner == owner)
            else {
                return;
            };
            match (
                stroke.modifiers == Modifiers::secondary_key(cx),
                stroke.key.as_str(),
            ) {
                (true, "c") => {
                    if let Some(slice) = text
                        .get(selected_range(active))
                        .filter(|slice| !slice.is_empty())
                    {
                        cx.write_to_clipboard(ClipboardItem::new_string(slice.to_owned()));
                    } else {
                        return;
                    }
                }
                (true, "a") => {
                    active.vertical_goal = None;
                    active.anchor = 0;
                    active.end = text.len();
                    window.refresh();
                }
                (_, key @ ("home" | "end")) if stroke.modifiers == Modifiers::shift() => {
                    geometry.extend_to_edge(active, key, rtl);
                    window.refresh();
                }
                (_, key @ ("home" | "end")) if stroke.modifiers == Modifiers::control_shift() => {
                    geometry.extend_to_edge(active, if key == "home" { "up" } else { "down" }, rtl);
                    window.refresh();
                }
                (_, key @ ("left" | "right" | "up" | "down"))
                    if cfg!(target_os = "macos")
                        && stroke.modifiers
                            == (Modifiers {
                                platform: true,
                                ..Modifiers::shift()
                            }) =>
                {
                    geometry.extend_to_edge(active, key, rtl);
                    window.refresh();
                }
                (_, key @ ("up" | "down")) if stroke.modifiers == Modifiers::shift() => {
                    let previous = active.end;
                    geometry.extend_vertical(active, key == "down");
                    active.reveal_end |= previous != active.end;
                    window.refresh();
                }
                (_, key @ ("left" | "right")) if stroke.modifiers.shift => {
                    let forward = (key == "right") != rtl;
                    let modifiers = stroke.modifiers;
                    let word = modifiers
                        == Modifiers {
                            alt: true,
                            ..Modifiers::shift()
                        }
                        || (!cfg!(target_os = "macos") && modifiers == Modifiers::control_shift());
                    if !word && modifiers != Modifiers::shift() {
                        return;
                    }
                    let boundary = match (word, forward) {
                        (false, false) => previous_boundary,
                        (false, true) => next_boundary,
                        (true, false) => previous_word_boundary,
                        (true, true) => next_word_boundary,
                    };
                    active.vertical_goal = None;
                    let end = boundary(&text, active.end);
                    active.reveal_end |= active.end != end;
                    active.end = end;
                    window.refresh();
                }
                (_, "escape") if !stroke.modifiers.modified() => {
                    selection.active = None;
                    window.blur(cx);
                }
                _ => return,
            }
            window.prevent_default();
            cx.stop_propagation();
        });
    }

    fn track_link_hover(&self, links: &LinkFocus, window: &mut Window, cx: &mut App) {
        let Some(hover) = links.hover.clone() else {
            return;
        };
        let (geometry, hitboxes, links) =
            (self.geometry.clone(), self.hitboxes.clone(), links.clone());
        let link_at = move |window: &Window, position| {
            hitboxes
                .iter()
                .any(|hitbox| hitbox.is_hovered(window))
                .then(|| links.at(&geometry, position))
                .flatten()
                .map(|link| link.index)
        };
        let previous = hover.read(cx);
        if previous.pointer_inside {
            let position = window.mouse_position();
            let index = link_at(window, position);
            if previous.index != index {
                let hover = hover.clone();
                window.defer(cx, move |window, cx| {
                    if hover.read(cx).pointer_inside && window.mouse_position() == position {
                        update_link_hover(&hover, index, true, cx);
                    }
                });
            }
        }
        let motion_hover = hover.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture {
                let index = link_at(window, event.position);
                let previous = motion_hover.read(cx);
                if !previous.pointer_inside || previous.index != index {
                    update_link_hover(&motion_hover, index, true, cx);
                }
            }
        });
        window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture && hover.read(cx).pointer_inside {
                update_link_hover(&hover, None, false, cx);
            }
        });
    }
}

fn selected_range(gesture: &Gesture) -> Range<usize> {
    gesture.anchor.min(gesture.end)..gesture.anchor.max(gesture.end)
}

pub(crate) fn selectable_plain_text(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
) -> impl IntoElement {
    SelectableText::new(Some(id.into()), text.into())
}

pub(crate) struct SelectableText {
    id: Option<ElementId>,
    text: StyledText,
    links: Option<Links>,
}

impl SelectableText {
    pub(crate) fn new(id: Option<ElementId>, text: SharedString) -> Self {
        Self {
            id,
            text: StyledText::new(text),
            links: None,
        }
    }

    pub(crate) fn styled(id: ElementId, text: StyledText) -> Self {
        Self {
            id: Some(id),
            text,
            links: None,
        }
    }

    pub(crate) fn linked(
        id: ElementId,
        text: StyledText,
        ranges: Vec<Range<usize>>,
        activate: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        let mut ranges: Vec<_> = ranges.into_iter().enumerate().collect();
        ranges.sort_by_key(|(_, range)| range.start);
        Self {
            id: Some(id),
            text,
            links: Some(Links {
                ranges,
                activate: Rc::new(activate),
                hover: None,
            }),
        }
    }

    pub(crate) fn track_hover(mut self, hover: Entity<LinkHover>) -> Self {
        if let Some(links) = &mut self.links {
            links.hover = Some(hover);
        }
        self
    }
}

impl Element for SelectableText {
    type RequestLayoutState = ();
    type PrepaintState = Option<(SelectionPaint, Option<LinkNodes>)>;

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.text.request_layout(None, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.text
            .prepaint(None, inspector, bounds, &mut (), window, cx);
        if !selection_enabled(cx) {
            return None;
        }

        let layout = self.text.layout();
        let height = layout.line_height();
        let can_clip = self.links.is_none() && height > Pixels::ZERO;
        let clip = window.content_mask().bounds;
        let vertically_clipped = bounds.top() < clip.top() || bounds.bottom() > clip.bottom();
        let fully_clipped = can_clip
            && (bounds.top() > clip.bottom()
                || (bounds.bottom() < clip.top()
                    && layout
                        .position_for_index(layout.len())
                        .is_some_and(|last| last.y + height < clip.top())));
        let owns_selection = || {
            existing_window_selection(window, cx).is_some_and(|selection| {
                selection.borrow().active.as_ref().is_some_and(|active| {
                    active
                        .owner
                        .matches_element(id, unscrolled_bounds(bounds, window))
                })
            })
        };
        if fully_clipped && !owns_selection() {
            return None;
        }

        let style = window.text_style();
        let lines = if can_clip
            && !fully_clipped
            && vertically_clipped
            && style.white_space == WhiteSpace::Nowrap
            && !owns_selection()
        {
            visible_nowrap_lines(bounds, clip, height)
        } else {
            0..usize::MAX
        };
        let text: SharedString = layout.text().into();
        let mut geometry = Geometry::new(text.clone());
        let mut area = bounds;
        area.origin.y += height * lines.start as f32;
        let rtl = direction(cx).is_rtl();
        let mut offset = 0;
        for (row, text) in text.split('\n').enumerate().take(lines.end) {
            if row >= lines.start
                && let Some(line) = layout.line_layout_for_index(offset)
            {
                geometry.push_wrapped(
                    &line,
                    text,
                    offset..offset + text.len(),
                    area,
                    height,
                    style.text_align,
                    rtl,
                );
                area.origin.y += height * (line.wrap_boundaries().len() + 1) as f32;
            }
            offset += text.len() + 1;
        }
        let link_nodes = id
            .zip(self.links.as_ref())
            .map(|(id, links)| LinkNodes::prepaint(id, links, &geometry, window, cx));
        SelectionPaint::prepaint(id, bounds, geometry, window, cx)
            .map(|selection| (selection, link_nodes))
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some((selection, links)) = prepaint {
            selection.paint_with_links(links.as_ref().map(|links| &links.focus), window, cx);
            if let Some(links) = links {
                links.paint_focus(&selection.geometry, window, cx);
            }
        }
        self.text
            .paint(None, inspector, bounds, &mut (), &mut (), window, cx);
        if let Some((_, Some(links))) = prepaint {
            for node in &mut links.nodes {
                node.paint(window, cx);
            }
        }
    }
}

fn visible_nowrap_lines(
    bounds: Bounds<Pixels>,
    clip: Bounds<Pixels>,
    line_height: Pixels,
) -> Range<usize> {
    let first = ((clip.top() - bounds.top()) / line_height).floor() as usize;
    let after_last = ((clip.bottom() - bounds.top()) / line_height).ceil() as usize;
    first.saturating_sub(1)..after_last.saturating_add(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn copy_all_uses_source_text_behind_ellipsis(cx: &mut gpui::TestAppContext) {
        use gpui::prelude::*;
        const CONTENT: &str = "Read the full guide to space travel 👩‍🚀 and beyond";
        struct Page(bool);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let text = crate::Text::new(CONTENT);
                div().w(px(90.)).child(if self.0 {
                    text.line_clamp(2)
                } else {
                    text.ellipsis()
                })
            }
        }
        cx.update(crate::init);
        for clamp in [false, true] {
            let (_, cx) = cx.add_window_view(|_, _| Page(clamp));
            let position = point(px(8.), px(8.));
            cx.simulate_event(MouseDownEvent {
                position,
                click_count: 2,
                button: MouseButton::Left,
                ..Default::default()
            });
            cx.simulate_mouse_up(position, MouseButton::Left, Default::default());
            let shortcuts = if cfg!(target_os = "macos") {
                [("cmd-c", "Read"), ("cmd-a cmd-c", CONTENT)]
            } else {
                [("ctrl-c", "Read"), ("ctrl-a ctrl-c", CONTENT)]
            };
            for (keys, expected) in shortcuts {
                cx.simulate_keystrokes(keys);
                let copied =
                    cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
                assert_eq!(copied.as_deref(), Some(expected));
            }
        }
    }

    #[gpui::test]
    fn vertical_selection_follows_visual_lines(cx: &mut gpui::TestAppContext) {
        use gpui::prelude::*;
        struct Page(&'static str);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(if self.0.contains('\n') {
                        px(200.)
                    } else {
                        px(64.)
                    })
                    .child(crate::Text::new(self.0).white_space(crate::TextWhiteSpace::BreakSpaces))
            }
        }
        cx.update(crate::init);
        for (text, steps) in [
            (
                "alpha beta\nx\nalpha beta",
                &[
                    ("shift-down", "alpha beta\nx"),
                    ("shift-down", "alpha beta\nx\nalpha"),
                    ("shift-up", "alpha beta\nx"),
                    ("shift-up", "alpha"),
                    ("shift-end", "alpha beta"),
                    (
                        "shift-home shift-right shift-right shift-right shift-right shift-right",
                        "alpha",
                    ),
                    ("shift-down shift-left shift-down", "alpha beta\nx\n"),
                ][..],
            ),
            (
                "alpha alpha alpha alpha",
                &[
                    ("shift-down", "alpha alpha"),
                    ("shift-down", "alpha alpha alpha"),
                    ("shift-up shift-up", "alpha"),
                    ("shift-down shift-home", "alpha "),
                    ("shift-end", "alpha alpha "),
                    ("ctrl-shift-end", "alpha alpha alpha alpha"),
                    ("ctrl-shift-home shift-right", "a"),
                ][..],
            ),
        ] {
            let (_, cx) = cx.add_window_view(|_, _| Page(text));
            let position = point(px(8.), px(8.));
            cx.simulate_event(MouseDownEvent {
                position,
                click_count: 2,
                button: MouseButton::Left,
                ..Default::default()
            });
            cx.simulate_mouse_up(position, MouseButton::Left, Default::default());
            for &(keys, expected) in steps {
                cx.simulate_keystrokes(keys);
                cx.simulate_keystrokes(if cfg!(target_os = "macos") {
                    "cmd-c"
                } else {
                    "ctrl-c"
                });
                let copied =
                    cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
                assert_eq!(copied.as_deref(), Some(expected), "{keys}");
            }
        }
    }

    #[gpui::test]
    fn adjust_selected_text_with_arrow_keys(cx: &mut gpui::TestAppContext) {
        use gpui::prelude::*;
        struct Page;
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .flex_col()
                    .child(crate::Text::new("alpha 👩‍💻 beta"))
                    .child(crate::Text::new("other paragraph"))
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Page);
        let position = point(px(8.), px(8.));
        cx.simulate_event(MouseDownEvent {
            position,
            click_count: 2,
            button: MouseButton::Left,
            ..Default::default()
        });
        cx.simulate_mouse_up(position, MouseButton::Left, Default::default());
        for (keys, expected) in [
            ("shift-right shift-right", "alpha 👩‍💻"),
            ("shift-left", "alpha "),
            ("shift-alt-right", "alpha 👩‍💻 beta"),
            ("shift-alt-left", "alpha 👩‍💻 "),
        ] {
            cx.simulate_keystrokes(keys);
            cx.simulate_keystrokes(if cfg!(target_os = "macos") {
                "cmd-c"
            } else {
                "ctrl-c"
            });
            let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
            assert_eq!(copied.as_deref(), Some(expected), "{keys}");
        }
    }

    #[gpui::test]
    fn keyboard_selection_reveals_long_lines_horizontally(cx: &mut gpui::TestAppContext) {
        use gpui::prelude::*;
        struct Page(gpui::ScrollHandle);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(72.)).child(
                    crate::ScrollContainer::new("code")
                        .axes(crate::ScrollAxes::Horizontal)
                        .with_scroll_handle(self.0.clone())
                        .child(
                            div().w(px(360.)).child(
                                crate::Text::new("one two three four five six seven").nowrap(),
                            ),
                        ),
                )
            }
        }
        cx.update(crate::init);
        let scroll = gpui::ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Page(scroll.clone()));
        let start = point(px(2.), px(8.));
        let end = point(px(19.), px(8.));
        cx.simulate_mouse_down(start, MouseButton::Left, Default::default());
        cx.simulate_mouse_move(end, MouseButton::Left, Default::default());
        cx.simulate_mouse_up(end, MouseButton::Left, Default::default());
        cx.simulate_keystrokes("shift-alt-right shift-alt-right shift-alt-right");
        cx.run_until_parked();
        assert!(scroll.offset().x < px(0.));
        assert_eq!(scroll.offset().y, px(0.));
        cx.simulate_keystrokes("shift-alt-left shift-alt-left shift-alt-left shift-alt-left");
        cx.run_until_parked();
        assert_eq!(scroll.offset().x, px(0.));
    }

    struct SelectionPage(gpui::ScrollHandle);
    impl gpui::Render for SelectionPage {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            use gpui::ParentElement;
            crate::ScrollContainer::new("page")
                .with_scroll_handle(self.0.clone())
                .height(px(48.))
                .child(
                    div().flex_none().child(
                        crate::Text::new("one\ntwo\nthree\nfour\nfive\nsix")
                            .white_space(crate::TextWhiteSpace::BreakSpaces),
                    ),
                )
        }
    }

    #[gpui::test]
    fn drag_selection_scrolls_until_release(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let scroll = gpui::ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| SelectionPage(scroll.clone()));
        let start = point(px(1.), px(8.));
        let end = point(px(70.), px(62.));
        cx.simulate_mouse_down(start, MouseButton::Left, Default::default());
        cx.simulate_mouse_move(end, MouseButton::Left, Default::default());
        for _ in 0..10 {
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
        assert!(scroll.max_offset().y > px(0.));
        assert_eq!(scroll.offset().y, -scroll.max_offset().y);
        cx.simulate_mouse_up(end, MouseButton::Left, Default::default());
        scroll.set_offset(point(px(0.), px(0.)));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, px(0.));
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-c"
        });
        let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
        assert_eq!(copied.as_deref(), Some("one\ntwo\nthree\nfour\nfive\nsix"));
    }

    #[gpui::test]
    fn keyboard_selection_reveals_endpoint_once(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let scroll = gpui::ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| SelectionPage(scroll.clone()));
        let position = point(px(8.), px(8.));
        cx.simulate_event(MouseDownEvent {
            position,
            click_count: 2,
            button: MouseButton::Left,
            ..Default::default()
        });
        cx.simulate_mouse_up(position, MouseButton::Left, Default::default());
        cx.simulate_keystrokes("shift-down shift-down shift-down shift-down shift-down");
        cx.run_until_parked();
        assert!(scroll.max_offset().y > px(0.));
        assert_eq!(scroll.offset().y, -scroll.max_offset().y);
        scroll.set_offset(point(px(0.), px(0.)));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, px(0.));
        cx.simulate_keystrokes("shift-left");
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, -scroll.max_offset().y);
        cx.simulate_keystrokes("shift-up shift-up shift-up shift-up shift-up");
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, px(0.));
        #[cfg(target_os = "macos")]
        {
            cx.simulate_keystrokes("cmd-shift-down");
            cx.run_until_parked();
            assert_eq!(scroll.offset().y, -scroll.max_offset().y);
            cx.simulate_keystrokes("cmd-shift-left cmd-c");
            let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
            assert_eq!(copied.as_deref(), Some("one\ntwo\nthree\nfour\nfive\n"));
            cx.simulate_keystrokes("cmd-shift-up shift-right cmd-shift-right cmd-c");
            cx.run_until_parked();
            assert_eq!(scroll.offset().y, px(0.));
            let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
            assert_eq!(copied.as_deref(), Some("one"));
        }
    }

    #[gpui::test]
    fn copy_after_scroll_preserves_the_selected_word(cx: &mut gpui::TestAppContext) {
        use gpui::prelude::*;
        struct Page(gpui::ScrollHandle);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .id("page")
                    .w(px(200.))
                    .h(px(80.))
                    .overflow_y_scroll()
                    .track_scroll(&self.0)
                    .child(div().h(px(400.)).child(crate::Text::new("alpha beta")))
            }
        }
        cx.update(crate::init);
        let scroll = gpui::ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Page(scroll.clone()));
        let position = point(px(8.), px(8.));
        cx.simulate_event(MouseDownEvent {
            position,
            click_count: 2,
            button: MouseButton::Left,
            ..Default::default()
        });
        cx.simulate_mouse_up(position, MouseButton::Left, Default::default());
        for y in [0., -3.25, -120., 0.] {
            scroll.set_offset(point(px(0.), px(y)));
            cx.update(|window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string("empty".into()));
                window.refresh();
            });
            cx.run_until_parked();
            assert_eq!(scroll.offset().y, px(y));
            cx.simulate_keystrokes(if cfg!(target_os = "macos") {
                "cmd-c"
            } else {
                "ctrl-c"
            });
            let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
            assert_eq!(copied.as_deref(), Some("alpha"), "scroll offset {y}");
        }
    }

    #[test]
    fn nowrap_selection_includes_the_lines_crossing_the_clip_edges() {
        let text = Bounds::new(point(px(0.0), px(-195.0)), size(px(800.0), px(900.0)));
        let clip = Bounds::new(point(px(0.0), px(5.0)), size(px(800.0), px(93.0)));
        assert_eq!(visible_nowrap_lines(text, clip, px(20.0)), 9..16);
    }

    #[test]
    fn multi_click_selection_extends_in_whole_units() {
        let mut gesture = Gesture {
            owner: Owner::Named(Vec::new(), "alpha beta gamma".into()),
            unit: SelectionUnit::Word,
            initial: 6..10,
            anchor: 6,
            end: 10,
            vertical_goal: None,
            reveal_end: false,
            press: point(px(0.0), px(0.0)),
            held: true,
            drag_position: None,
            selected: true,
            pressed_link: None,
        };
        assert!(gesture.extend(0..5));
        assert_eq!(selected_range(&gesture), 0..10);
        assert!(gesture.extend(11..16));
        assert_eq!(selected_range(&gesture), 6..16);
        assert!(gesture.extend(6..10));
        assert_eq!(selected_range(&gesture), 6..10);
    }

    #[test]
    fn a_paragraph_stops_at_an_explicit_line_break() {
        let text = "café section\nnext section";
        let range = paragraph_range_at(text, "café".len());
        assert_eq!(&text[range], "café section\n");
        let last = paragraph_range_at(text, text.len());
        assert_eq!(&text[last], "next section");
    }
}
