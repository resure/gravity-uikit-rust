use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, Bounds, DispatchPhase, Div, Element, Font, FontStyle, FontWeight,
    GlobalElementId, InspectorElementId, LayoutId, MouseButton, MouseDownEvent, Pixels, Rgba,
    ScrollHandle, SharedString, Style, TextRun, Window, canvas, font, prelude::*, px,
};
use gravity_uikit::{
    ScrollAxes, ScrollContainerState, TextStyled, TextVariant, h_flex, scroll_horizontal_on_key,
    styling::keyboard_focus_ring,
    theme::{Direction, Theme},
    v_flex,
};
use serde::Deserialize;

use super::{Page, Run};
use crate::viewport::{focus_reveal, focus_scroll_marker};

const CELL_X: Pixels = px(13.0);
const CELL_Y: Pixels = px(6.0);
const CELL_INSET: Pixels = px(27.0);
const TEXT_SIZE: Pixels = px(14.0);

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum CellAlign {
    Start,
    End,
    Left,
    Right,
    Center,
}

impl CellAlign {
    fn apply(self, cell: Div, rtl: bool) -> Div {
        match self {
            Self::Left => cell.text_left(),
            Self::Right => cell.text_right(),
            Self::Center => cell.text_center(),
            Self::Start if rtl => cell.text_right(),
            Self::End if !rtl => cell.text_right(),
            Self::Start | Self::End => cell.text_left(),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct ColumnWidth {
    minimum: Pixels,
    preferred: Pixels,
}

#[derive(PartialEq)]
struct CellFonts {
    text: Font,
    code: Font,
}

impl CellFonts {
    fn new(theme: &Theme) -> Self {
        let text = TextVariant::Body2.metrics(theme);
        let code = TextVariant::CodeInline2.metrics(theme);
        let mut text_font = font(theme.font_family(text.font_family));
        text_font.weight = text.font_weight;
        let mut code_font = font(theme.font_family(code.font_family));
        code_font.weight = code.font_weight;
        Self {
            text: text_font,
            code: code_font,
        }
    }

    fn for_run(&self, run: &Run, heading: bool) -> Font {
        let mut font = if run.code { &self.code } else { &self.text }.clone();
        if heading || run.bold {
            font.weight = FontWeight::SEMIBOLD;
        }
        if run.italic {
            font.style = FontStyle::Italic;
        }
        font
    }
}

struct TableLayout {
    fonts: CellFonts,
    columns: Vec<ColumnWidth>,
    row_sizes: Option<TableRowSizes>,
}

#[derive(Clone)]
struct TableRowSizes {
    window_width: Pixels,
    width: Pixels,
    heights: Rc<[Pixels]>,
}

struct PassiveRow {
    body: AnyElement,
    height: Pixels,
}

impl IntoElement for PassiveRow {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for PassiveRow {
    type RequestLayoutState = ();
    type PrepaintState = bool;

    fn id(&self) -> Option<gpui::ElementId> {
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
        let mut style = Style::default();
        style.size.height = self.height.into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        if !window.content_mask().bounds.intersects(&bounds) {
            return false;
        }
        self.body.layout_as_root(bounds.size.into(), window, cx);
        self.body.prepaint_at(bounds.origin, window, cx);
        true
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        visible: &mut bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        if *visible {
            self.body.paint(window, cx);
        }
    }
}

#[derive(Default)]
struct TableState {
    scroll: ScrollHandle,
    scrollbar: ScrollContainerState,
    layout: Option<TableLayout>,
    keeps_selection_rows: bool,
}

pub(super) fn render(
    page: &Page<'_>,
    id: &str,
    rows: &[Vec<Vec<Run>>],
    align: &[Vec<CellAlign>],
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let state = window.use_keyed_state(
        SharedString::from(format!("{id}-table-state")),
        cx,
        |_, _| TableState::default(),
    );
    let fonts = CellFonts::new(page.theme);
    if state
        .read(cx)
        .layout
        .as_ref()
        .is_none_or(|layout| layout.fonts != fonts)
    {
        let columns = column_widths(rows, &fonts, window);
        state.update(cx, |state, _| {
            state.layout = Some(TableLayout {
                fonts,
                columns,
                row_sizes: None,
            })
        });
    }
    let geometry = state.clone();
    let interaction = state.clone();
    let state = state.read(cx);
    let keeps_selection_rows = state.keeps_selection_rows;
    let layout = state.layout.as_ref().unwrap();
    let window_width = window.viewport_size().width;
    let measured = layout
        .row_sizes
        .as_ref()
        .filter(|rows| rows.window_width == window_width)
        .cloned();
    let cached = if keeps_selection_rows || window.is_inspector_picking(cx) {
        None
    } else {
        measured.clone()
    };
    let columns = &layout.columns;
    let (minimum, preferred) = columns
        .iter()
        .fold((px(1.0), px(1.0)), |(minimum, preferred), column| {
            (minimum + column.minimum, preferred + column.preferred)
        });
    let scroll = state.scroll.clone();
    let scrollbar = state.scrollbar.clone();
    let direction = if page.rtl {
        Direction::Rtl
    } else {
        Direction::Ltr
    };
    let colors = &page.theme.color;
    let (text, stripe) = if page.theme.mode.is_dark() {
        (
            colors.private_white_750_solid,
            colors.private_white_200_solid.blend(Rgba {
                a: 0.5,
                ..colors.private_cool_grey_300_solid
            }),
        )
    } else {
        (
            colors.private_cool_grey_950_solid,
            colors.base_generic_ultralight,
        )
    };

    let table = v_flex()
        .w_full()
        .min_w(minimum)
        .max_w(preferred)
        .flex_shrink_0()
        .border_b_1()
        .border_color(colors.line_generic)
        .when_else(
            page.rtl,
            |table| table.border_l_1(),
            |table| table.border_r_1(),
        )
        .on_children_prepainted({
            let heights_in_use = cached.is_some();
            move |bounds, window, cx| {
                let Some(first) = bounds.first() else { return };
                if measured
                    .as_ref()
                    .is_some_and(|cache| cache.width == first.size.width)
                {
                    return;
                }
                let row_sizes = if !heights_in_use {
                    Some(TableRowSizes {
                        window_width,
                        width: first.size.width,
                        heights: bounds.iter().map(|row| row.size.height).collect(),
                    })
                } else {
                    None
                };
                geometry.update(cx, |state, _| {
                    if let Some(layout) = &mut state.layout {
                        layout.row_sizes = row_sizes;
                    }
                });
                if heights_in_use {
                    window.defer(cx, |window, _| window.refresh());
                }
            }
        })
        .children(rows.iter().enumerate().map(|(row, cells)| {
            let body = h_flex()
                .w_full()
                .when(page.rtl, |row| row.flex_row_reverse())
                .when(row > 0 && row % 2 == 0, |row| row.bg(stripe))
                .children(columns.iter().enumerate().map(|(column, width)| {
                    let runs = cells.get(column).map(Vec::as_slice).unwrap_or_default();
                    let align = align
                        .get(row)
                        .and_then(|styles| styles.get(column))
                        .copied()
                        .unwrap_or(if row == 0 {
                            CellAlign::Center
                        } else {
                            CellAlign::Start
                        });
                    let contents = page.inline_text(
                        &format!("{id}-{row}-{column}"),
                        runs,
                        TextVariant::Body2,
                        text.into(),
                        row == 0,
                    );
                    let cell = v_flex()
                        .justify_center()
                        .flex_basis(width.minimum)
                        .flex_shrink_0()
                        .min_w(width.minimum)
                        .overflow_hidden()
                        .px(CELL_X)
                        .py(CELL_Y)
                        .border_t_1()
                        .border_color(colors.line_generic)
                        .when_else(page.rtl, |cell| cell.border_r_1(), |cell| cell.border_l_1())
                        .whitespace_normal()
                        .text_variant(TextVariant::Body2, page.theme)
                        .text_size(TEXT_SIZE)
                        .line_height(px(24.0))
                        .child(contents);
                    let mut cell = align.apply(cell, page.rtl);
                    cell.style().flex_grow = Some(f32::from(width.preferred - width.minimum));
                    cell
                }))
                .into_any_element();
            let interactive = cells.iter().flatten().any(|run| run.href.is_some());
            if let Some(height) = cached
                .as_ref()
                .and_then(|cache| cache.heights.get(row))
                .filter(|_| !interactive)
            {
                PassiveRow {
                    body,
                    height: *height,
                }
                .into_any_element()
            } else {
                body
            }
        }));

    let release_rows = interaction.clone();
    let pointer_bounds = scroll.clone();
    let viewport = h_flex()
        .id(SharedString::from(format!("{id}-table-scroll")))
        .relative()
        .w_full()
        .min_w_0()
        .max_w(preferred)
        .capture_any_mouse_down(move |event, window, cx| {
            if event.button == MouseButton::Left && !interaction.read(cx).keeps_selection_rows {
                interaction.update(cx, |state, _| state.keeps_selection_rows = true);
                window.refresh();
            }
        })
        .child(table)
        .child(focus_scroll_marker(&scroll, Axis::Horizontal))
        .when(keeps_selection_rows, |viewport| {
            viewport.child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| {
                        let state = release_rows.clone();
                        let scroll = pointer_bounds.clone();
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                            if phase == DispatchPhase::Capture
                                && event.button == MouseButton::Left
                                && !scroll.bounds().contains(&event.position)
                            {
                                state.update(cx, |state, _| state.keeps_selection_rows = false);
                                window.refresh();
                            }
                        });
                    },
                )
                .absolute()
                .size_0(),
            )
        });
    let (focus, reveal) = focus_reveal(format!("{id}-table-focus"), window, cx);
    let focusable = scroll.max_offset().width > Pixels::ZERO || focus.is_focused(window);
    let focus = focus.tab_stop(focusable);
    let key_focus = focus.clone();
    let region = scrollbar
        .wrap_with_direction(
            viewport,
            &scroll,
            ScrollAxes::Horizontal,
            direction,
            page.theme,
        )
        .w_full()
        .max_w(preferred)
        .child(reveal)
        .when(focusable, |region| {
            keyboard_focus_ring(
                region
                    .track_focus(&focus)
                    .on_key_down(move |event, window, cx| {
                        if key_focus.is_focused(window) {
                            scroll_horizontal_on_key(&scroll, event, window, cx);
                        }
                    }),
                &focus,
                colors.line_focus,
                px(-2.0),
                window,
                cx,
            )
        });
    h_flex()
        .w_full()
        .min_w_0()
        .when(page.rtl, |parent| parent.justify_end())
        .child(region)
}

fn column_widths(rows: &[Vec<Vec<Run>>], fonts: &CellFonts, window: &Window) -> Vec<ColumnWidth> {
    let mut columns = vec![ColumnWidth::default(); rows.iter().map(Vec::len).max().unwrap_or(0)];
    for (row, cells) in rows.iter().enumerate() {
        for (column, cell) in columns.iter_mut().zip(cells) {
            let width = cell_width(cell, row == 0, fonts, window);
            column.minimum = column.minimum.max(width.minimum);
            column.preferred = column.preferred.max(width.preferred);
        }
    }
    columns
}

fn cell_width(runs: &[Run], heading: bool, fonts: &CellFonts, window: &Window) -> ColumnWidth {
    let mut text = String::new();
    let mut styles = Vec::with_capacity(runs.len());
    let mut widest_word = px(0.0);
    let mut word = px(0.0);
    for run in runs {
        let font = fonts.for_run(run, heading);
        text.push_str(&run.text);
        let style = TextRun {
            len: run.text.len(),
            font,
            color: Default::default(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        if run.code {
            let code = measured_width(&run.text, std::slice::from_ref(&style), window);
            widest_word = widest_word.max(word).max(code);
            word = px(0.0);
        } else {
            for part in run.text.split_inclusive(char::is_whitespace) {
                let trimmed = part.trim_end_matches(char::is_whitespace);
                if !trimmed.is_empty() {
                    let mut fragment = style.clone();
                    fragment.len = trimmed.len();
                    word += measured_width(trimmed, &[fragment], window);
                }
                if trimmed.len() != part.len() {
                    widest_word = widest_word.max(word);
                    word = px(0.0);
                }
            }
        }
        styles.push(style);
    }
    let minimum = widest_word.max(word).ceil();
    let preferred = measured_width(&text, &styles, window).ceil().max(minimum);
    ColumnWidth {
        minimum: minimum + CELL_INSET,
        preferred: preferred + CELL_INSET,
    }
}

fn measured_width(text: &str, runs: &[TextRun], window: &Window) -> Pixels {
    window
        .text_system()
        .shape_text(text.to_owned().into(), TEXT_SIZE, runs, None, None)
        .map(|lines| {
            lines
                .iter()
                .map(|line| line.width())
                .max()
                .unwrap_or_default()
        })
        .unwrap_or_default()
}
