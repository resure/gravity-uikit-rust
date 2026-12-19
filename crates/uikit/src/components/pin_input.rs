//! Gravity [`PinInput`] — a one-time-code style input with N boxes.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `PinInput/PinInput.{tsx,scss}`: N cells (22/26/34/42px
//! wide for `s/m/l/xl`, gap 6/8/10/12px), numeric or alphanumeric input, masking, placeholder,
//! disabled/error states, a responsive mode and note/error text below.
//!
//! One native input handler follows the active cell. The cells preserve gaps in controlled
//! values, support one Tab stop for the group, and follow Gravity’s arrow, Backspace, paste,
//! and completion behavior. Native paste filters characters to the configured input type.
//! Browser form submission and the one-time-code autofill attribute are web-only.

use std::{ops::Range, rc::Rc};

use gpui::{
    App, BorderStyle, Bounds, ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, FocusHandle, Hsla, IntoElement, MouseButton, ParentElement, Pixels,
    Point, RenderOnce, SharedString, Styled, TextRun, UTF16Selection, Window, canvas, div, fill,
    point, prelude::*, px, quad, size as size_px,
};

use crate::components::text_input::{
    Backspace, Copy, Cut, Delete, Down, End, Home, Left, Paste, Right, SelectAll, SelectDown,
    SelectLeft, SelectRight, SelectUp, TextInputSize, Up,
};
use crate::styling::{h_flex, v_flex};
use crate::theme::{ActiveTheme, Theme, direction};
use crate::typography::{Text, TextColor, TextStyled as _, TextVariant};

/// The kind of characters a [`PinInput`] accepts, mirroring Gravity's `type` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PinInputType {
    /// Digits only (`type="numeric"`). The default.
    #[default]
    Numeric,
    /// ASCII letters and digits (`type="alphanumeric"`).
    Alphanumeric,
}

impl PinInputType {
    /// The Gravity CSS/type name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Numeric => "numeric",
            Self::Alphanumeric => "alphanumeric",
        }
    }

    fn allows(self, character: char) -> bool {
        match self {
            Self::Numeric => character.is_ascii_digit(),
            Self::Alphanumeric => character.is_ascii_alphanumeric(),
        }
    }
}

type PinChangeHandler = Rc<dyn Fn(&Vec<String>, &mut Window, &mut App)>;

/// A Gravity PIN / one-time-code input.
#[derive(IntoElement)]
pub struct PinInput {
    id: SharedString,
    accessibility_label: SharedString,
    value: Option<Vec<String>>,
    default_value: Vec<String>,
    auto_focus: bool,
    focus_handle: Option<FocusHandle>,
    length: usize,
    size: TextInputSize,
    input_type: PinInputType,
    mask: bool,
    placeholder: Option<SharedString>,
    hint: Option<SharedString>,
    error_message: Option<SharedString>,
    invalid: bool,
    disabled: bool,
    responsive: bool,
    on_change: Option<PinChangeHandler>,
    on_complete: Option<PinChangeHandler>,
}

impl std::fmt::Debug for PinInput {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PinInput")
            .field("id", &self.id)
            .field("length", &self.length)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl PinInput {
    /// A pin input with the given id (used for its keyed editing state).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            accessibility_label: "PIN code".into(),
            value: None,
            default_value: Vec::new(),
            auto_focus: false,
            focus_handle: None,
            length: 4,
            size: TextInputSize::M,
            input_type: PinInputType::Numeric,
            mask: false,
            placeholder: None,
            hint: None,
            error_message: None,
            invalid: false,
            disabled: false,
            responsive: false,
            on_change: None,
            on_complete: None,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = label.into();
        self
    }

    /// The cells (Gravity `value?: string[]`).
    pub fn value(mut self, value: Vec<impl Into<SharedString>>) -> Self {
        self.value = Some(
            value
                .into_iter()
                .map(Into::into)
                .map(String::from)
                .collect(),
        );
        self
    }

    /// Convenience: a flat value; the characters fill the cells in inline order.
    pub fn value_text(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into().chars().map(|c| c.to_string()).collect());
        self
    }

    /// The initial cells for an uncontrolled field (Gravity `defaultValue`).
    pub fn default_value(mut self, value: Vec<impl Into<SharedString>>) -> Self {
        self.default_value = value
            .into_iter()
            .map(Into::into)
            .map(String::from)
            .collect();
        self
    }

    /// Focuses the first cell on mount (Gravity `autoFocus`).
    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    /// Lets an associated label focus the active cell.
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// The number of cells (Gravity `length`, default `4`).
    pub fn length(mut self, length: usize) -> Self {
        self.length = length.max(1);
        self
    }

    /// The size of the cells.
    pub fn size(mut self, size: TextInputSize) -> Self {
        self.size = size;
        self
    }

    /// Which characters are accepted (Gravity `type`).
    pub fn input_type(mut self, input_type: PinInputType) -> Self {
        self.input_type = input_type;
        self
    }

    /// Mask the cells with bullets (Gravity `mask`).
    pub fn mask(mut self, mask: bool) -> Self {
        self.mask = mask;
        self
    }

    /// Placeholder shown in the empty cells (Gravity `placeholder`).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Note/help text rendered below the cells.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Marks the input as invalid and shows the message below the cells.
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.invalid = true;
        self.error_message = Some(message.into());
        self
    }

    /// Marks the input as invalid without a message.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Let the cells fill the available width (Gravity `responsive`).
    pub fn responsive(mut self, responsive: bool) -> Self {
        self.responsive = responsive;
        self
    }

    /// Called whenever the user changes the cells.
    pub fn on_change(
        mut self,
        handler: impl Fn(&Vec<String>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called once every cell is filled.
    pub fn on_complete(
        mut self,
        handler: impl Fn(&Vec<String>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }
}

/// The width of one cell (Gravity `--_--item-width`).
pub fn pin_item_width(size: TextInputSize) -> Pixels {
    match size {
        TextInputSize::Xs => px(18.0),
        TextInputSize::S => px(22.0),
        TextInputSize::M => px(26.0),
        TextInputSize::L => px(34.0),
        TextInputSize::Xl => px(42.0),
    }
}

/// The gap between cells (Gravity `--_--gap`).
pub fn pin_item_gap(size: TextInputSize) -> Pixels {
    match size {
        TextInputSize::Xs => px(4.0),
        TextInputSize::S => px(6.0),
        TextInputSize::M => px(8.0),
        TextInputSize::L => px(10.0),
        TextInputSize::Xl => px(12.0),
    }
}

fn normalize_cells(cells: &[String], length: usize) -> Vec<String> {
    (0..length)
        .map(|index| {
            cells
                .get(index)
                .and_then(|cell| cell.chars().next())
                .map(|character| character.to_string())
                .unwrap_or_default()
        })
        .collect()
}

fn replacement(
    cells: &[String],
    active: usize,
    input: &str,
    input_type: PinInputType,
) -> Option<(Vec<String>, usize)> {
    let entered: Vec<_> = input.chars().filter(|c| input_type.allows(*c)).collect();
    let start = match entered.len() {
        0 => return None,
        1 => active,
        _ => 0,
    };
    let end = start + entered.len();
    let mut next = cells.to_vec();
    for (cell, character) in next.iter_mut().skip(start).zip(entered) {
        *cell = character.to_string();
    }
    Some((next, if end < cells.len() { end } else { active }))
}

struct PinEditing {
    handle: FocusHandle,
    cells: Vec<String>,
    active: usize,
    selected: bool,
    marked: String,
    mark_selection: Range<usize>,
    controlled: bool,
    disabled: bool,
    masked: bool,
    input_type: PinInputType,
    on_change: Option<PinChangeHandler>,
    on_complete: Option<PinChangeHandler>,
}

impl PinEditing {
    fn new(cells: Vec<String>, handle: Option<FocusHandle>, cx: &mut Context<Self>) -> Self {
        Self {
            handle: handle.unwrap_or_else(|| cx.focus_handle()).tab_stop(true),
            cells,
            active: 0,
            selected: false,
            marked: String::new(),
            mark_selection: 0..0,
            controlled: false,
            disabled: false,
            masked: false,
            input_type: PinInputType::Numeric,
            on_change: None,
            on_complete: None,
        }
    }

    fn focus_cell(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.disabled {
            window.focus(&self.handle, cx);
            self.move_to(index, cx);
        }
    }

    fn move_to(&mut self, cell: usize, cx: &mut Context<Self>) {
        self.active = cell.min(self.cells.len() - 1);
        self.selected = false;
        self.marked.clear();
        cx.notify();
    }

    fn change(&mut self, cells: Vec<String>, window: &mut Window, cx: &mut Context<Self>) {
        if cells == self.cells {
            return;
        }
        if !self.controlled {
            self.cells.clone_from(&cells);
        }
        if let Some(change) = self.on_change.clone() {
            change(&cells, window, cx);
        }
        if cells.iter().all(|cell| !cell.is_empty())
            && let Some(complete) = self.on_complete.clone()
        {
            complete(&cells, window, cx);
        }
        cx.notify();
    }

    fn insert(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if let Some((cells, active)) = replacement(&self.cells, self.active, text, self.input_type)
        {
            self.change(cells, window, cx);
            self.move_to(active, cx);
        }
    }

    fn delete(&mut self, backspace: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        let index = if backspace && self.cells[self.active].is_empty() {
            self.active.saturating_sub(1)
        } else {
            self.active
        };
        let mut cells = self.cells.clone();
        cells[index].clear();
        self.change(cells, window, cx);
        self.move_to(index, cx);
    }

    fn editing_text(&self) -> &str {
        if self.marked.is_empty() {
            &self.cells[self.active]
        } else {
            &self.marked
        }
    }

    fn copy_selected(&self, cx: &mut App) {
        let text = &self.cells[self.active];
        if self.selected && !self.masked && !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        }
    }
}

impl EntityInputHandler for PinEditing {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let text = self.editing_text();
        let snap = |offset| {
            let mut utf16 = 0;
            for (byte, character) in text.char_indices() {
                if utf16 >= offset {
                    return (byte, utf16);
                }
                utf16 += character.len_utf16();
            }
            (text.len(), utf16)
        };
        let (start, from) = snap(range.start);
        let (end, to) = snap(range.end.max(range.start));
        *adjusted = Some(from..to);
        Some(text[start..end].to_owned())
    }

    fn selected_text_range(
        &mut self,
        ignore_disabled: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        if self.disabled && ignore_disabled {
            return None;
        }
        let end = self.editing_text().encode_utf16().count();
        let range = if !self.marked.is_empty() {
            self.mark_selection.clone()
        } else if self.selected {
            0..end
        } else {
            end..end
        };
        Some(UTF16Selection {
            range,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        (!self.marked.is_empty()).then(|| 0..self.marked.encode_utf16().count())
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let committed = std::mem::take(&mut self.marked);
        self.insert(&committed, window, cx);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.marked.clear();
        self.insert(text, window, cx);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.disabled {
            self.marked = text.into();
            let end = self.marked.encode_utf16().count();
            self.mark_selection =
                selection.map_or(end..end, |range| range.start.min(end)..range.end.min(end));
            cx.notify();
        }
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.editing_text().encode_utf16().count())
    }
}

fn bind_keys<E: InteractiveElement>(mut root: E, state: Entity<PinEditing>, rtl: bool) -> E {
    macro_rules! bind {
        ($action:ty, $operation:expr) => {{
            let state = state.clone();
            root = root.on_action(move |_: &$action, window, cx| {
                state.update(cx, |pin, cx| $operation(pin, window, cx));
            });
        }};
    }
    let previous = |pin: &mut PinEditing, _: &mut Window, cx: &mut Context<_>| {
        pin.move_to(pin.active.saturating_sub(1), cx);
    };
    let next = |pin: &mut PinEditing, _: &mut Window, cx: &mut Context<_>| {
        pin.move_to(pin.active + 1, cx);
    };
    if rtl {
        bind!(Left, next);
        bind!(SelectLeft, next);
        bind!(Right, previous);
        bind!(SelectRight, previous);
    } else {
        bind!(Left, previous);
        bind!(SelectLeft, previous);
        bind!(Right, next);
        bind!(SelectRight, next);
    }
    bind!(Up, previous);
    bind!(SelectUp, previous);
    bind!(Down, next);
    bind!(SelectDown, next);
    bind!(Home, |pin: &mut PinEditing, _, cx| pin.move_to(0, cx));
    bind!(End, |pin: &mut PinEditing, _, cx| pin
        .move_to(pin.cells.len() - 1, cx));
    bind!(Backspace, |pin: &mut PinEditing, window, cx| pin
        .delete(true, window, cx));
    bind!(Delete, |pin: &mut PinEditing, window, cx| pin
        .delete(false, window, cx));
    bind!(SelectAll, |pin: &mut PinEditing, _, cx: &mut Context<_>| {
        pin.selected = true;
        cx.notify();
    });
    bind!(Copy, |pin: &mut PinEditing, _, cx: &mut Context<_>| pin
        .copy_selected(cx));
    bind!(Cut, |pin: &mut PinEditing, window, cx: &mut Context<_>| {
        if pin.selected && !pin.masked {
            pin.copy_selected(cx);
            pin.delete(false, window, cx);
        }
    });
    bind!(Paste, |pin: &mut PinEditing,
                  window,
                  cx: &mut Context<_>| {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            pin.insert(&text, window, cx);
        }
    });
    root
}

fn pin_cell(
    id: ElementId,
    index: usize,
    state: &Entity<PinEditing>,
    active: bool,
    accessibility_label: Option<&SharedString>,
    placeholder: Option<&SharedString>,
    invalid: bool,
    size: TextInputSize,
    theme: &Theme,
    cx: &App,
) -> impl IntoElement {
    let pin = state.read(cx);
    let disabled = pin.disabled;
    let value = if active {
        pin.editing_text()
    } else {
        &pin.cells[index]
    };
    let selected = active && pin.selected && !value.is_empty();
    let placeholder_visible = value.is_empty() && !active;
    let label: SharedString = if placeholder_visible {
        placeholder.cloned().unwrap_or_default()
    } else if pin.masked && !value.is_empty() {
        "•".repeat(value.chars().count()).into()
    } else {
        value.to_string().into()
    };
    let border: Hsla = if disabled {
        Hsla::transparent_black()
    } else if invalid {
        theme.color.line_danger.into()
    } else if active {
        theme.color.line_generic_active.into()
    } else {
        theme.color.line_generic.into()
    };
    let hover: Hsla = if invalid || active {
        border
    } else {
        theme.color.line_generic_hover.into()
    };
    let background: Hsla = if disabled {
        theme.color.base_generic_accent_disabled.into()
    } else {
        Hsla::transparent_black()
    };
    let color: Hsla = if disabled || placeholder_visible {
        theme.color.text_hint.into()
    } else {
        theme.color.text_primary.into()
    };
    let metrics = size.text_metrics(theme);
    let radius = size.radius(theme);
    let mut cell = div()
        .id(id)
        .when_some(accessibility_label, |cell, name| {
            let count = pin.cells.len();
            cell.role(if pin.masked {
                gpui::Role::PasswordInput
            } else {
                gpui::Role::TextInput
            })
            .aria_label(format!("{} of {count}, {name}", index + 1))
            .aria_position_in_set(index + 1)
            .aria_size_of_set(count)
            .when(!value.is_empty(), |cell| cell.aria_value(label.clone()))
            .when(placeholder_visible, |cell| {
                cell.when_some(placeholder.cloned(), |cell, text| {
                    cell.aria_placeholder(text)
                })
            })
            .when(active, |cell| cell.aria_active_descendant())
            .when(!disabled, |cell| {
                let state = state.clone();
                cell.on_a11y_action(gpui::accesskit::Action::Focus, move |_, window, cx| {
                    state.update(cx, |pin, cx| pin.focus_cell(index, window, cx));
                })
            })
            .a11y_synthetic_children(move |tree| {
                if invalid {
                    tree.parent_node()
                        .set_invalid(gpui::accesskit::Invalid::True);
                }
                if disabled {
                    tree.parent_node().set_disabled();
                }
            })
        })
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .h(size.height())
        .rounded(radius)
        .border_1()
        .border_color(border)
        .bg(background)
        .text_metrics(metrics, theme)
        .text_color(color)
        .whitespace_nowrap()
        .child(
            div()
                .overflow_hidden()
                .when(selected, |label| label.bg(theme.color.base_selection))
                .child(label.clone()),
        );
    if !disabled {
        let state = state.clone();
        cell = cell
            .cursor(CursorStyle::IBeam)
            .hover(move |style| style.border_color(hover))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                state.update(cx, |pin, cx| pin.focus_cell(index, window, cx));
            });
    }
    if active {
        let ring: Hsla = if invalid {
            theme.color.line_danger.into()
        } else {
            theme.color.line_focus.into()
        };
        let face = theme.body_font();
        let handle = pin.handle.clone();
        let input = state.clone();
        cell = cell.child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, cx| {
                    window.handle_input(&handle, ElementInputHandler::new(bounds, input), cx);
                    window.paint_quad(quad(
                        bounds.dilate(px(2.0)),
                        radius + px(2.0),
                        Hsla::transparent_black(),
                        px(2.0),
                        ring,
                        BorderStyle::Solid,
                    ));
                    if !selected {
                        let mut font = gpui::font(face.clone());
                        font.weight = metrics.font_weight;
                        let line = window.text_system().layout_line(
                            label.as_ref(),
                            metrics.font_size,
                            &[TextRun {
                                len: label.len(),
                                font,
                                color,
                                background_color: None,
                                underline: None,
                                strikethrough: None,
                            }],
                            None,
                        );
                        let point =
                            bounds.center() + point(line.width * 0.5, -metrics.line_height * 0.5);
                        window.paint_quad(fill(
                            Bounds {
                                origin: point,
                                size: size_px(px(1.0), metrics.line_height),
                            },
                            color,
                        ));
                    }
                },
            )
            .absolute()
            .inset_0(),
        );
    }
    cell
}

impl RenderOnce for PinInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::components::text_input::init(cx);
        let state = window.use_keyed_state(
            ElementId::Name(format!("{}-editing", self.id).into()),
            cx,
            |window, cx| {
                let state = PinEditing::new(
                    normalize_cells(
                        self.value.as_deref().unwrap_or(&self.default_value),
                        self.length,
                    ),
                    self.focus_handle.clone(),
                    cx,
                );
                if self.auto_focus && !self.disabled {
                    window.focus(&state.handle, cx);
                }
                state
            },
        );
        state.update(cx, |pin, _| {
            if let Some(handle) = &self.focus_handle {
                pin.handle = handle.clone().tab_stop(true);
            }
            pin.controlled = self.value.is_some();
            if let Some(value) = &self.value {
                pin.cells = normalize_cells(value, self.length);
            } else {
                pin.cells.resize(self.length, String::new());
            }
            pin.active = pin.active.min(self.length - 1);
            pin.disabled = self.disabled;
            pin.masked = self.mask;
            pin.input_type = self.input_type;
            pin.on_change = self.on_change.clone();
            pin.on_complete = self.on_complete.clone();
            if self.disabled || !pin.handle.is_focused(window) {
                pin.selected = false;
                pin.marked.clear();
            }
        });

        let pin = state.read(cx);
        let focused = !pin.disabled && pin.handle.is_focused(window);
        let handle = pin.handle.clone();
        let theme = cx.theme();
        let rtl = direction(cx).is_rtl();
        let mut cells = h_flex()
            .when(rtl, Styled::flex_row_reverse)
            .gap(pin_item_gap(self.size));
        if self.responsive {
            cells = cells.w_full();
        }
        for index in 0..self.length {
            let cell = pin_cell(
                ElementId::Name(format!("{}-cell-{index}", self.id).into()),
                index,
                &state,
                focused && index == pin.active,
                window.is_a11y_active().then_some(&self.accessibility_label),
                self.placeholder.as_ref(),
                self.invalid,
                self.size,
                theme,
                cx,
            );
            cells = cells.child(if self.responsive {
                div().flex_1().min_w_0().child(cell)
            } else {
                div()
                    .w(pin_item_width(self.size))
                    .flex_shrink_0()
                    .child(cell)
            });
        }
        let error = self.error_message.filter(|_| self.invalid);
        let mut root = v_flex()
            .id(ElementId::Name(self.id))
            .role(gpui::Role::Group)
            .aria_label(self.accessibility_label)
            .when_some(error.clone().or_else(|| self.hint.clone()), |root, text| {
                root.aria_description(text)
            })
            .child(cells);
        if self.responsive {
            root = root.w_full();
        }
        if !self.disabled {
            root = bind_keys(
                root.key_context("TextInput").track_focus(&handle),
                state,
                rtl,
            );
        }
        if error.is_some() || self.hint.is_some() {
            let mut additional = h_flex()
                .when(rtl, |row| row.flex_row_reverse().text_right())
                .justify_between()
                .w_full()
                .pt(px(2.0))
                .gap(px(8.0));
            if let Some(message) = error {
                additional = additional.child(
                    Text::new(message)
                        .variant(TextVariant::Body1)
                        .color(TextColor::Danger),
                );
            }
            if let Some(hint) = self.hint {
                additional = additional.child(
                    div()
                        .when_else(
                            rtl,
                            |note| note.mr(gpui::auto()),
                            |note| note.ml(gpui::auto()),
                        )
                        .child(Text::new(hint).variant(TextVariant::Body1)),
                );
            }
            root = root.child(additional);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn pin_accessibility_follows_paste_and_keyboard_focus(cx: &mut gpui::TestAppContext) {
        #[derive(Default)]
        struct Code {
            changes: Vec<Vec<String>>,
            completions: usize,
        }
        impl gpui::Render for Code {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                PinInput::new("test-pin")
                    .accessibility_label("Verification code")
                    .mask(true)
                    .placeholder("–")
                    .error("Incorrect PIN")
                    .on_change(cx.listener(|this, value: &Vec<String>, _, _| {
                        this.changes.push(value.clone())
                    }))
                    .on_complete(cx.listener(|this, _, _, _| this.completions += 1))
            }
        }
        cx.update(crate::init);
        let (code, cx) = cx.add_window_view(|_, _| Code::default());
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        let focus = |cx: &mut gpui::VisualTestContext, index: usize, filled: usize| {
            cx.run_until_parked();
            let tree = cx
                .update(|window, _| window.debug_a11y_tree_json())
                .unwrap();
            assert!(tree.contains(r#""tab_stop_count": 1"#));
            assert_eq!(tree.matches(r#""role": "PasswordInput""#).count(), 4);
            assert_eq!(tree.matches(r#""value":"#).count(), filled);
            assert_eq!(tree.matches(r#""value": "•""#).count(), filled);
            assert!(tree.contains("Incorrect PIN"));
            let (_, focus) = tree
                .split_once(r#""active_descendant_focus": ""#)
                .expect("focused cell");
            let (node, _) = focus.split_once('"').unwrap();
            let (_, active) = tree.split_once(&format!(r#""{node}": {{"#)).unwrap();
            assert!(
                active
                    .split_once('}')
                    .unwrap()
                    .0
                    .contains(&format!("{index} of 4, Verification code")),
                "{tree}"
            );
        };
        focus(cx, 1, 0);
        cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("123".into())));
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-v"
        } else {
            "ctrl-v"
        });
        focus(cx, 4, 3);
        cx.simulate_keystrokes("4 left");
        focus(cx, 3, 4);
        cx.simulate_keystrokes("backspace backspace");
        focus(cx, 2, 2);
        cx.update(|_, cx| {
            let code = code.read(cx);
            assert_eq!(code.completions, 1);
            assert_eq!(code.changes.last().unwrap(), &["1", "", "", "4"]);
        });
    }

    #[test]
    fn normalizes_cells_without_shifting_holes_and_keeps_first_character() {
        let original = ["1", "", "34"].map(String::from);
        assert_eq!(normalize_cells(&original, 4), ["1", "", "3", ""]);
    }

    #[test]
    fn single_edits_replace_the_target_and_advance_only_before_the_last_cell() {
        let cells = ["1", "", "", "4"].map(String::from);
        assert_eq!(
            replacement(&cells, 2, "3", PinInputType::Numeric),
            Some((["1", "", "3", "4"].map(String::from).to_vec(), 3))
        );
        assert_eq!(
            replacement(&cells, 3, "6", PinInputType::Numeric),
            Some((["1", "", "", "6"].map(String::from).to_vec(), 3))
        );
        assert_eq!(replacement(&cells, 1, "x", PinInputType::Numeric), None);
    }

    #[test]
    fn multi_character_edits_start_at_zero_and_keep_focus_when_full() {
        let cells = ["1", "", "3", "4"].map(String::from);
        let alpha = PinInputType::Alphanumeric;
        assert_eq!(
            replacement(&cells, 3, "ab", alpha),
            Some((["a", "b", "3", "4"].map(String::from).to_vec(), 2))
        );
        assert_eq!(
            replacement(&cells, 2, "abcdE", alpha),
            Some((["a", "b", "c", "d"].map(String::from).to_vec(), 2))
        );
    }

    #[test]
    fn pin_metrics_match_gravity() {
        assert_eq!(pin_item_width(TextInputSize::S), px(22.0));
        assert_eq!(pin_item_width(TextInputSize::M), px(26.0));
        assert_eq!(pin_item_width(TextInputSize::L), px(34.0));
        assert_eq!(pin_item_width(TextInputSize::Xl), px(42.0));
        assert_eq!(pin_item_gap(TextInputSize::S), px(6.0));
        assert_eq!(pin_item_gap(TextInputSize::M), px(8.0));
        assert_eq!(pin_item_gap(TextInputSize::L), px(10.0));
        assert_eq!(pin_item_gap(TextInputSize::Xl), px(12.0));
    }
}
