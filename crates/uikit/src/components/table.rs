//! Gravity-style [`Table`], following the legacy `@gravity-ui/uikit` table.
//!
//! This desktop table follows the legacy `@gravity-ui/uikit` v8.3.0 table's visual metrics.
//! The modern `@gravity-ui/table` provides its own larger set of behaviors.
//!
//! * **Row separators** use `line-generic`, exactly like the legacy table that used to ship in
//!   `@gravity-ui/uikit` (`src/components/legacy/Table/Table.scss`: `border-block-end: 1px solid
//!   line-generic`, `text-accent` header cells, `body-1` cells).
//! * **Hover** uses `base-simple-hover-solid` and **selection** uses `base-selection` /
//!   `base-selection-hover`; **disabled** rows fade with `opacity: 0.3`, exactly like the legacy
//!   table.
//! * **Striped rows** use `base-generic-ultralight`.
//! * Cell padding follows the legacy table exactly: `11px 8px 10px` on body cells with `12px` on
//!   the outer edges (`g-table__cell_edge-padding`), so an `m` row plus its separator is 40px.
//!   The header uses the legacy `text-accent` (semibold `text-primary`) treatment.
//!
//! Tables support custom header and body cells, row callbacks, controlled selection, and
//! fixed and flexible column widths. Application code supplies sorting, multi-selection,
//! and settings through these controls. Column resizing, pagination, and
//! virtualization are available in the web's separate `@gravity-ui/table` package.

use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, Hsla, IntoElement, MouseButton, ParentElement,
    Pixels, RenderOnce, ScrollHandle, SharedString, Styled, TextAlign, Window, div, prelude::*, px,
};

use crate::components::{ScrollAxes, ScrollContainer, TableColumnSticky};
use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, direction, spacing};
use crate::typography::{Text, TextWordBreak};

mod sticky;
use sticky::{StickyCells, StickyColors};

/// The horizontal alignment of a [`TableColumn`] and its cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableCellAlign {
    /// Start of the cell (the default).
    #[default]
    Start,
    /// Centred.
    Center,
    /// End of the cell.
    End,
}

impl TableCellAlign {
    fn physical(self, rtl: bool) -> Self {
        match (self, rtl) {
            (Self::Start, true) => Self::End,
            (Self::End, true) => Self::Start,
            _ => self,
        }
    }

    fn text_align(self) -> TextAlign {
        match self {
            Self::Start => TextAlign::Left,
            Self::Center => TextAlign::Center,
            Self::End => TextAlign::Right,
        }
    }

    /// The Gravity CSS name, e.g. `"center"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

/// The size of a table (component extension; metrics follow the legacy table paddings).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableSize {
    /// 30px rows, 6px block padding (`s`).
    S,
    /// 40px rows, 11px block padding (`m`). The default.
    #[default]
    M,
    /// 50px rows, 16px block padding (`l`).
    L,
}

impl TableSize {
    pub const ALL: [Self; 3] = [Self::S, Self::M, Self::L];

    /// The Gravity CSS-style name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
        }
    }

    /// The top cell padding (`padding-block-start` of the legacy table cell).
    pub const fn padding_block(self) -> Pixels {
        match self {
            Self::S => px(6.0),
            Self::M => px(11.0),
            Self::L => px(16.0),
        }
    }

    /// The bottom cell padding. The legacy cell is `11px … 10px`; every size keeps the 1px
    /// asymmetry so that a row plus its `line-generic` separator is an exact round number.
    pub const fn padding_block_end(self) -> Pixels {
        match self {
            Self::S => px(5.0),
            Self::M => px(10.0),
            Self::L => px(15.0),
        }
    }
}

/// The inline cell padding of the legacy table (`padding: 11px var(--g-spacing-2) 10px`).
const CELL_PADDING_INLINE: Pixels = spacing::X2;

/// The larger inline padding of the first/last cell (`g-table__cell_edge-padding`).
const CELL_PADDING_EDGE: Pixels = spacing::X3;

/// One cell of a [`TableRow`]: either plain text or a custom GPUI element.
pub enum TableCell {
    /// A text cell, styled with the table's body typography and state colour.
    Text(SharedString),
    /// A custom cell element, rendered as-is (except for column alignment).
    Element(AnyElement),
}

impl TableCell {
    /// A text cell.
    pub fn text(content: impl Into<SharedString>) -> Self {
        Self::Text(content.into())
    }

    /// A custom element cell.
    pub fn element(element: impl IntoElement) -> Self {
        Self::Element(element.into_any_element())
    }
}

impl From<&str> for TableCell {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string().into())
    }
}

impl From<String> for TableCell {
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<SharedString> for TableCell {
    fn from(value: SharedString) -> Self {
        Self::Text(value)
    }
}

impl fmt::Debug for TableCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(text) => f.debug_tuple("Text").field(text).finish(),
            Self::Element(_) => f.debug_tuple("Element").finish_non_exhaustive(),
        }
    }
}

/// One column of a [`Table`].
#[derive(Clone, Debug, PartialEq)]
pub struct TableColumn {
    title: SharedString,
    width: Option<Pixels>,
    min_width: Option<Pixels>,
    align: TableCellAlign,
    sticky: Option<TableColumnSticky>,
}

impl TableColumn {
    /// A column with a header title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            width: None,
            min_width: None,
            align: TableCellAlign::Start,
            sticky: None,
        }
    }

    /// A fixed column width; flexible (`flex_1`) when unset.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// The minimum width of a flexible column.
    pub fn min_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_width = Some(width.into());
        self
    }

    fn layout(&self, cell: Div) -> Div {
        match self.width {
            Some(width) => cell.w(width).flex_shrink_0(),
            None => cell.flex_1().min_w(self.min_width.unwrap_or(Pixels::ZERO)),
        }
    }

    /// The alignment of the header and its cells.
    pub fn align(mut self, align: TableCellAlign) -> Self {
        self.align = align;
        self
    }

    pub fn sticky(mut self, side: TableColumnSticky) -> Self {
        self.sticky = Some(side);
        self
    }
}

/// One data row of a [`Table`].
#[derive(Debug)]
pub struct TableRow {
    id: SharedString,
    cells: Vec<TableCell>,
    selected: bool,
    disabled: bool,
    interactive: bool,
}

impl TableRow {
    /// An empty row with `id` (row identity for selection and focus).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            cells: Vec::new(),
            selected: false,
            disabled: false,
            interactive: false,
        }
    }

    /// The row cells, in column order.
    pub fn cells(mut self, cells: impl IntoIterator<Item = impl Into<TableCell>>) -> Self {
        self.cells = cells.into_iter().map(Into::into).collect();
        self
    }

    /// A statically selected row (combine with the controlled [`Table::selected`]).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// A disabled row: hint text, no pointer interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds the legacy interactive row's pointer cursor and hover style.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// The row id.
    pub fn id(&self) -> &SharedString {
        &self.id
    }
}

/// A controlled desktop table following Gravity's legacy table metrics.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Table, TableCellAlign, TableColumn, TableRow};
/// # fn build() -> impl gpui::IntoElement {
/// Table::new("services")
///     .column(TableColumn::new("Name"))
///     .column(TableColumn::new("CPU").align(TableCellAlign::End))
///     .row(TableRow::new("api").cells(["api", "12%"]))
///     .striped(true)
///     .on_row_click(|_id, _window, _cx| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct Table {
    id: SharedString,
    columns: Vec<TableColumn>,
    header_cells: BTreeMap<usize, AnyElement>,
    rows: Vec<TableRow>,
    size: TableSize,
    striped: bool,
    fit_columns: bool,
    word_wrap: bool,
    hoverable: bool,
    selectable: bool,
    selected: Option<SharedString>,
    empty_label: SharedString,
    on_select: Option<Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>>,
    on_row_click: Option<Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>>,
    on_row_middle_click: Option<Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>>,
}

impl Table {
    /// An empty table.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            columns: Vec::new(),
            header_cells: BTreeMap::new(),
            rows: Vec::new(),
            size: TableSize::M,
            striped: false,
            fit_columns: false,
            word_wrap: false,
            hoverable: true,
            selectable: false,
            selected: None,
            empty_label: "No data".into(),
            on_select: None,
            on_row_click: None,
            on_row_middle_click: None,
        }
    }

    /// Replaces the columns.
    pub fn columns(mut self, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        self.columns = columns.into_iter().collect();
        self
    }

    /// Appends one column.
    pub fn column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }

    /// Renders a custom header for the given zero-based column.
    pub fn header_cell(mut self, column: usize, element: impl IntoElement) -> Self {
        self.header_cells.insert(column, element.into_any_element());
        self
    }

    /// Replaces the rows.
    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows = rows.into_iter().collect();
        self
    }

    /// Appends one row.
    pub fn row(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    /// The table size (component extension, default `m`).
    pub fn size(mut self, size: TableSize) -> Self {
        self.size = size;
        self
    }

    /// Sizes the table to its columns when all column widths are fixed.
    pub fn fit_columns(mut self, fit: bool) -> Self {
        self.fit_columns = fit;
        self
    }

    pub fn word_wrap(mut self, wrap: bool) -> Self {
        self.word_wrap = wrap;
        self
    }

    /// Stripes even rows with `base-generic-ultralight`.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Row hover highlight (default `true`).
    pub fn hoverable(mut self, hoverable: bool) -> Self {
        self.hoverable = hoverable;
        self
    }

    /// Enables single-row selection.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// The selected row id (controlled).
    pub fn selected(mut self, selected: Option<SharedString>) -> Self {
        self.selected = selected;
        self
    }

    /// The label shown when the table has no rows.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// Called with the row id when a selectable row is activated.
    pub fn on_select(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Called with the row id whenever a row is clicked (regardless of selection).
    pub fn on_row_click(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_click = Some(Rc::new(handler));
        self
    }
    /// Called when the middle mouse button is pressed on an enabled row.
    pub fn on_row_middle_click(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_middle_click = Some(Rc::new(handler));
        self
    }
}

impl fmt::Debug for Table {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Table")
            .field("id", &self.id)
            .field("columns", &self.columns)
            .field("rows", &self.rows)
            .field("size", &self.size)
            .field("striped", &self.striped)
            .field("word_wrap", &self.word_wrap)
            .field("selectable", &self.selectable)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

/// Builds one cell container with the table's paddings and alignment.
///
/// The legacy table puts `8px` inline padding on every cell, but `12px` on the outer edges
/// (`&__cell_edge-padding`: `first-child`/`last-child`), which `leading`/`trailing` mirror.
fn cell_container(
    theme: &Theme,
    size: TableSize,
    align: TableCellAlign,
    leading: bool,
    trailing: bool,
    rtl: bool,
) -> Div {
    let (left, right) = if rtl {
        (trailing, leading)
    } else {
        (leading, trailing)
    };
    let container = h_flex()
        .items_center()
        .pl(if left {
            CELL_PADDING_EDGE
        } else {
            CELL_PADDING_INLINE
        })
        .pr(if right {
            CELL_PADDING_EDGE
        } else {
            CELL_PADDING_INLINE
        })
        .pt(size.padding_block())
        .pb(size.padding_block_end())
        .text_size(theme.typography.body_1.font_size)
        .line_height(theme.typography.body_1.line_height);
    match align {
        TableCellAlign::Start => container.justify_start(),
        TableCellAlign::Center => container.justify_center(),
        TableCellAlign::End => container.justify_end(),
    }
}

fn cell_text(
    content: SharedString,
    align: TableCellAlign,
    word_wrap: bool,
    selectable: bool,
) -> Div {
    let text = Text::new(content)
        .inherit_typography()
        .inherit_color()
        .selectable(selectable);
    div()
        .w_full()
        .min_w_0()
        .text_align(align.text_align())
        .child(if word_wrap {
            text.word_break(TextWordBreak::BreakWord)
        } else {
            text.ellipsis()
        })
}

fn row_cells<R: ParentElement>(
    row: R,
    cells: impl IntoIterator<Item = (Option<TableColumnSticky>, AnyElement)>,
    scroll: Option<&ScrollHandle>,
    rtl: bool,
    colors: StickyColors,
) -> R {
    if let Some(scroll) = scroll {
        row.child(StickyCells {
            cells: cells.into_iter().collect(),
            scroll: scroll.clone(),
            rtl,
            colors,
        })
    } else {
        row.children(cells.into_iter().map(|(_, cell)| cell))
    }
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let rtl = direction(cx).is_rtl();
        let Self {
            id,
            columns,
            mut header_cells,
            rows,
            size,
            striped,
            fit_columns,
            word_wrap,
            hoverable,
            selectable,
            selected,
            empty_label,
            on_select,
            on_row_click,
            on_row_middle_click,
        } = self;

        let scroll = columns
            .iter()
            .any(|column| column.sticky.is_some())
            .then(|| {
                window
                    .use_keyed_state((id.clone(), 0usize), cx, |_, _| ScrollHandle::new())
                    .read(cx)
                    .clone()
            });
        let surface: Hsla = theme.color.base_background.into();
        let minimum_width = columns
            .iter()
            .filter_map(|column| column.width.or(column.min_width))
            .fold(Pixels::ZERO, |width, column| width + column);
        let fit_columns = fit_columns
            && !columns.is_empty()
            && columns.iter().all(|column| column.width.is_some());
        let wrap = |table: gpui::Stateful<Div>| {
            if minimum_width == Pixels::ZERO && scroll.is_none() {
                return table.into_any_element();
            }
            div()
                .w_full()
                .min_w_0()
                .flex_shrink_0()
                .child(
                    ScrollContainer::new(format!("{id}-viewport"))
                        .axes(ScrollAxes::Horizontal)
                        .when_some(scroll.clone(), |container, handle| {
                            container.with_scroll_handle(handle)
                        })
                        .child(table.when(fit_columns && rtl, |table| table.ml_auto())),
                )
                .into_any_element()
        };
        let mut table = v_flex()
            .id(ElementId::Name(id.clone()))
            .font_family(theme.body_font())
            .when_else(
                fit_columns,
                |table| table.w(minimum_width),
                |table| table.w_full(),
            )
            .min_w(minimum_width);
        let column_count = columns.len();

        // Header row: `text-accent` cells (Gravity's legacy table head).
        if !columns.is_empty() {
            let header = h_flex()
                .w_full()
                .when(rtl, Styled::flex_row_reverse)
                .items_center()
                .border_b_1()
                .border_color(theme.color.line_generic);
            let cells = columns.iter().enumerate().map(|(column_index, column)| {
                let align = column.align.physical(rtl);
                let content = header_cells.remove(&column_index).unwrap_or_else(|| {
                    cell_text(column.title.clone(), align, word_wrap, true).into_any_element()
                });
                let cell = cell_container(
                    &theme,
                    size,
                    align,
                    column_index == 0,
                    column_index + 1 == column_count,
                    rtl,
                )
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.color.text_primary)
                .child(content);
                (column.sticky, column.layout(cell).into_any_element())
            });
            table = table.child(row_cells(
                header,
                cells,
                scroll.as_ref(),
                rtl,
                StickyColors {
                    row: None,
                    pinned: surface,
                    hover: None,
                },
            ));
        }

        if rows.is_empty() {
            return wrap(
                table.child(
                    div()
                        .w_full()
                        .min_w(minimum_width)
                        .pt(size.padding_block())
                        .pb(size.padding_block_end())
                        .border_b_1()
                        .border_color(Hsla::transparent_black())
                        .text_size(theme.typography.body_1.font_size)
                        .line_height(theme.typography.body_1.line_height)
                        .text_color(theme.color.text_primary)
                        .text_center()
                        .child(empty_label),
                ),
            );
        }

        let row_count = rows.len();
        for (index, row) in rows.into_iter().enumerate() {
            let row_selected = row.selected || selected.as_ref() == Some(&row.id);
            let disabled = row.disabled;
            let striped_background: Hsla = if striped && index % 2 == 1 {
                theme.color.base_generic_ultralight.into()
            } else {
                Hsla::transparent_black()
            };
            let background = if row_selected {
                theme.color.base_selection.into()
            } else {
                striped_background
            };
            let hover_background = if row_selected {
                Hsla::from(theme.color.base_selection_hover)
            } else {
                Hsla::from(theme.color.base_simple_hover_solid)
            };
            let (background, hover_background) = if scroll.is_some() {
                (surface.blend(background), surface.blend(hover_background))
            } else {
                (background, hover_background)
            };
            // `.g-table__row_disabled { opacity: 0.3 }` — the whole row fades, the cell
            // colours themselves stay.
            let text_color: Hsla = theme.color.text_primary.into();
            let clickable =
                !disabled && (selectable || on_select.is_some() || on_row_click.is_some());
            let hover = (!disabled && (clickable || row.interactive || hoverable))
                .then_some(hover_background);

            let element_id = ElementId::Name(format!("{id}-row-{}", row.id).into());
            let focus_handle = if clickable {
                Some(keyed_focus_handle(element_id.clone(), window, cx).0)
            } else {
                None
            };
            let focus_ring = theme.shadows.focus_ring.clone();
            let row_id = row.id.clone();
            let select_handler = on_select.clone();
            let click_handler = on_row_click.clone();
            let activate_row = clickable.then(|| {
                Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    if let Some(handler) = &click_handler {
                        handler(row_id.clone(), window, cx);
                    }
                    if selectable && let Some(handler) = &select_handler {
                        handler(row_id.clone(), window, cx);
                    }
                })
            });
            let middle_click = on_row_middle_click.as_ref().filter(|_| !disabled);

            let mut row_element = h_flex()
                .id(element_id)
                .w_full()
                .when(rtl, Styled::flex_row_reverse)
                .items_center()
                .when(scroll.is_none(), |row| {
                    row.bg(background)
                        .when_some(hover, |row, color| row.hover(move |style| style.bg(color)))
                })
                .text_color(text_color)
                .when(disabled, |row_element| row_element.opacity(0.3))
                .font_family(theme.body_font())
                .border_b_1()
                .border_color(if index + 1 < row_count {
                    Hsla::from(theme.color.line_generic)
                } else {
                    Hsla::transparent_black()
                });

            if let Some(focus_handle) = focus_handle.as_ref() {
                row_element = row_element
                    .track_focus(focus_handle)
                    .focus(move |row_element| row_element.shadow(focus_ring.clone()));
            }

            if disabled {
                row_element = row_element.cursor_default();
            } else if clickable || row.interactive {
                row_element = row_element.cursor_pointer();
            }
            if let Some(activate) = activate_row.clone() {
                row_element =
                    row_element.on_click(move |event, window, cx| activate(event, window, cx));
            }

            if let Some(handler) = middle_click.cloned() {
                let row_id = row.id.clone();
                row_element =
                    row_element.on_mouse_down(MouseButton::Middle, move |_, window, cx| {
                        handler(row_id.clone(), window, cx);
                    });
            }

            let mut cells = row.cells.into_iter();
            let cells = columns.iter().enumerate().map(|(column_index, column)| {
                let content = cells.next();
                let align = column.align.physical(rtl);
                let mut cell = cell_container(
                    &theme,
                    size,
                    align,
                    column_index == 0,
                    column_index + 1 == column_count,
                    rtl,
                );
                cell = column.layout(cell);
                if let Some(content) = content {
                    match content {
                        TableCell::Text(text) => {
                            cell = cell.child(cell_text(
                                text,
                                align,
                                word_wrap,
                                !clickable && !row.interactive && !disabled,
                            ))
                        }
                        TableCell::Element(element) => {
                            cell = cell.child(element);
                        }
                    }
                }
                let element = if column.sticky.is_some() {
                    let mut pinned = cell.id(("sticky-cell", column_index));
                    if disabled {
                        pinned = pinned.cursor_default();
                    } else if clickable || row.interactive {
                        pinned = pinned.cursor_pointer();
                    }
                    if let Some(activate) = activate_row.clone() {
                        pinned =
                            pinned.on_click(move |event, window, cx| activate(event, window, cx));
                    }
                    if let Some(focus) = focus_handle.clone() {
                        pinned = pinned.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            if !window.default_prevented() {
                                window.focus(&focus, cx);
                                window.prevent_default();
                            }
                        });
                    }
                    if let Some(handler) = middle_click.cloned() {
                        let id = row.id.clone();
                        pinned = pinned.on_mouse_down(MouseButton::Middle, move |_, window, cx| {
                            handler(id.clone(), window, cx)
                        });
                    }
                    pinned.into_any_element()
                } else {
                    cell.into_any_element()
                };
                (column.sticky, element)
            });
            table = table.child(row_cells(
                row_element,
                cells,
                scroll.as_ref(),
                rtl,
                StickyColors {
                    row: Some(background),
                    pinned: background,
                    hover,
                },
            ));
        }

        wrap(table)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn only_wrapping_cells_grow_for_multiple_words(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                v_flex().w(px(70.)).children(
                    [
                        ("short", "City", false),
                        ("clipped", "Campitello di Fassa", false),
                        ("wrapped", "Campitello di Fassa", true),
                    ]
                    .map(|(id, content, wrap)| {
                        div().debug_selector(move || id.into()).child(
                            Table::new(id)
                                .word_wrap(wrap)
                                .column(TableColumn::new("City").width(px(70.)))
                                .row(TableRow::new("1").cells([content])),
                        )
                    }),
                )
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.run_until_parked();
        let mut height = |id| cx.debug_bounds(id).unwrap().size.height;
        assert_eq!(height("short"), height("clipped"));
        assert!(height("wrapped") > height("clipped"));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn wide_table_scrolls_horizontally_inside_vertical_page(cx: &mut gpui::TestAppContext) {
        struct Page(ScrollHandle);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(200.)).child(
                    ScrollContainer::new("page")
                        .height(px(140.))
                        .with_scroll_handle(self.0.clone())
                        .child(
                            Table::new("records")
                                .columns([
                                    TableColumn::new("Name").width(px(120.)),
                                    TableColumn::new("Region").min_width(px(200.)),
                                ])
                                .row(TableRow::new("record").cells([
                                    TableCell::text("Name"),
                                    TableCell::element(
                                        div().size(px(12.)).debug_selector(|| "region".into()),
                                    ),
                                ])),
                        )
                        .child(div().h(px(400.)).flex_none()),
                )
            }
        }
        cx.update(crate::init);
        let page = ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Page(page.clone()));
        cx.run_until_parked();
        assert!(page.max_offset().y >= px(330.));
        let start = cx.debug_bounds("region").unwrap().left();
        let swipe = |cx: &mut gpui::VisualTestContext, x, y| {
            cx.simulate_event(gpui::ScrollEvent {
                position: gpui::point(px(30.), px(30.)),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(x), px(y))),
                touch_phase: gpui::TouchPhase::Started,
                ..Default::default()
            });
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        };
        swipe(cx, -55., -1.);
        assert_eq!(cx.debug_bounds("region").unwrap().left(), start - px(55.));
        assert_eq!(page.offset().y, px(0.));
        swipe(cx, -1., -20.);
        assert_eq!(page.offset().y, px(-20.));
        assert_eq!(cx.debug_bounds("region").unwrap().left(), start - px(55.));
    }

    #[test]
    fn alignment_names_match_legacy_table_classes() {
        assert_eq!(TableCellAlign::Start.name(), "start");
        assert_eq!(TableCellAlign::Center.name(), "center");
        assert_eq!(TableCellAlign::End.name(), "end");
    }

    #[test]
    fn size_paddings_follow_legacy_cell_padding() {
        assert_eq!(TableSize::S.padding_block(), px(6.0));
        assert_eq!(TableSize::M.padding_block(), px(11.0));
        assert_eq!(TableSize::L.padding_block(), px(16.0));
        assert_eq!(TableSize::M.padding_block_end(), px(10.0));
        assert_eq!(CELL_PADDING_INLINE, spacing::X2);
        assert_eq!(CELL_PADDING_EDGE, spacing::X3);
    }

    #[test]
    fn cells_convert_from_text_types() {
        let cell: TableCell = "text".into();
        assert!(matches!(cell, TableCell::Text(_)));
        let cell: TableCell = SharedString::from("text").into();
        assert!(matches!(cell, TableCell::Text(_)));
    }
}
