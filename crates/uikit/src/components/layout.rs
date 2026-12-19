//! Gravity UI 8.3.0 layout primitives, with mobile-first values resolved against the window width.

use gpui::{
    AlignItems, AnyElement, App, Div, FlexDirection, FlexWrap, Global, GridPlacement, IntoElement,
    JustifyContent, Pixels, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    prelude::*, px,
};

use crate::styling::StyledExt as _;
use crate::theme::{ActiveTheme, spacing};

mod areas;
#[path = "layout/spacing.rs"]
mod layout_spacing;
mod mirror;
mod provider;
mod tracks;

pub use areas::GridAreas;
pub use layout_spacing::{LayoutSpacing, layout_spacing_base};
use layout_spacing::{SpacingInsets, apply_box_spacing};
pub use provider::LayoutProvider;
use provider::container_spacing;
pub(crate) use provider::{LayoutSettings, capture_layout_scope, with_layout_scope};
pub use tracks::{GridAutoFlow, GridItemAlignment, GridTrack, GridTrackBreadth, GridTrackMax};

/// Gravity's viewport breakpoints in mobile-first order.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(usize)]
pub enum Breakpoint {
    #[default]
    Xs,
    S,
    M,
    L,
    Xl,
    X2l,
    X3l,
}

impl Breakpoint {
    const ALL: [Self; 7] = [
        Self::Xs,
        Self::S,
        Self::M,
        Self::L,
        Self::Xl,
        Self::X2l,
        Self::X3l,
    ];

    /// The active breakpoint for a window, including application overrides.
    pub fn current(window: &Window, cx: &App) -> Self {
        layout_breakpoints(cx).at(window.viewport_size().width)
    }

    pub const fn name(self) -> &'static str {
        ["xs", "s", "m", "l", "xl", "2xl", "3xl"][self as usize]
    }
}

/// Minimum widths for XS through 3XL. Applications can override the defaults through GPUI globals.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LayoutBreakpoints([u16; 7]);

impl LayoutBreakpoints {
    /// Construct a breakpoint table in mobile-first order.
    pub const fn new(widths: [u16; 7]) -> Self {
        Self(widths)
    }

    pub fn minimum(self, breakpoint: Breakpoint) -> Pixels {
        px(f32::from(self.0[breakpoint as usize]))
    }

    /// Resolve the largest active breakpoint; widths below the first threshold use XS.
    pub fn at(self, width: Pixels) -> Breakpoint {
        Breakpoint::ALL
            .into_iter()
            .rev()
            .find(|breakpoint| width >= self.minimum(*breakpoint))
            .unwrap_or(Breakpoint::Xs)
    }
}

impl Default for LayoutBreakpoints {
    fn default() -> Self {
        Self::new([0, 576, 768, 980, 1200, 1400, 1920])
    }
}

impl Global for LayoutBreakpoints {}

/// Read the nearest provider's viewport breakpoints or the application defaults.
pub fn layout_breakpoints(cx: &App) -> LayoutBreakpoints {
    capture_layout_scope(cx)
        .map(|scope| scope.breakpoints)
        .or_else(|| cx.try_global::<LayoutBreakpoints>().copied())
        .unwrap_or_default()
}

/// Customize breakpoints and refresh existing windows.
pub fn set_layout_breakpoints(cx: &mut App, breakpoints: LayoutBreakpoints) {
    cx.set_global(breakpoints);
    cx.refresh_windows();
}

/// A value that carries forward until a higher breakpoint supplies an override.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Responsive<T>([Option<T>; 7]);

impl<T> Responsive<T> {
    pub fn new(base: T) -> Self {
        Self::default().at(Breakpoint::Xs, base)
    }

    pub fn at(mut self, breakpoint: Breakpoint, value: T) -> Self {
        self.0[breakpoint as usize] = Some(value);
        self
    }

    pub fn resolve(&self, breakpoint: Breakpoint) -> Option<&T> {
        self.0[..=breakpoint as usize]
            .iter()
            .rev()
            .find_map(Option::as_ref)
    }
}

impl<T> Default for Responsive<T> {
    fn default() -> Self {
        Self(std::array::from_fn(|_| None))
    }
}

impl<T> From<T> for Responsive<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

#[derive(Default)]
struct LayoutGaps {
    gap: Responsive<LayoutSpacing>,
    row: Responsive<LayoutSpacing>,
    column: Responsive<LayoutSpacing>,
}

impl LayoutGaps {
    fn resolved(&self, breakpoint: Breakpoint, cx: &App) -> gpui::Size<Option<Pixels>> {
        let fallback = self.gap.resolve(breakpoint);
        let resolve = |value: &Responsive<LayoutSpacing>| {
            value
                .resolve(breakpoint)
                .or(fallback)
                .map(|space| space.resolve(cx))
        };
        gpui::size(resolve(&self.column), resolve(&self.row))
    }

    fn apply(&self, element: Div, breakpoint: Breakpoint, cx: &App) -> Div {
        let gap = self.resolved(breakpoint, cx);
        element
            .when_some(gap.width, |element, value| element.gap_x(value))
            .when_some(gap.height, |element, value| element.gap_y(value))
    }
}

/// A flex layout container (Gravity `Flex`/`Row`/`Col`).
#[derive(IntoElement)]
pub struct Flex {
    direction: Responsive<FlexDirection>,
    gaps: LayoutGaps,
    padding: SpacingInsets,
    margin: SpacingInsets,
    align: Option<AlignItems>,
    justify: Option<JustifyContent>,
    wrap: Option<FlexWrap>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Flex {
    /// A flex container with the given direction.
    pub fn new(direction: FlexDirection) -> Self {
        Self {
            direction: direction.into(),
            gaps: LayoutGaps::default(),
            padding: SpacingInsets::default(),
            margin: SpacingInsets::default(),
            align: None,
            justify: None,
            wrap: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// A horizontal flex container with centered items.
    pub fn row() -> Self {
        Self::new(FlexDirection::Row).items_center()
    }

    /// A vertical flex container.
    pub fn column() -> Self {
        Self::new(FlexDirection::Column)
    }

    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        let gap: Pixels = gap.into();
        self.gaps.gap = gap.into();
        self
    }

    pub fn responsive_direction(mut self, direction: Responsive<FlexDirection>) -> Self {
        self.direction = direction;
        self
    }

    pub fn responsive_gap(mut self, gap: Responsive<Pixels>) -> Self {
        self.gaps.gap = gap.into();
        self
    }

    pub fn row_gap(mut self, gap: impl Into<Responsive<Pixels>>) -> Self {
        self.gaps.row = gap.into().into();
        self
    }

    pub fn column_gap(mut self, gap: impl Into<Responsive<Pixels>>) -> Self {
        self.gaps.column = gap.into().into();
        self
    }

    pub fn spacing_gap(mut self, gap: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.gaps.gap = gap.into();
        self
    }

    pub fn spacing_row_gap(mut self, gap: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.gaps.row = gap.into();
        self
    }

    pub fn spacing_column_gap(mut self, gap: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.gaps.column = gap.into();
        self
    }

    pub fn padding(mut self, padding: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.padding.all = padding.into();
        self
    }

    pub fn margin(mut self, margin: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.margin.all = margin.into();
        self
    }

    pub fn items_center(mut self) -> Self {
        self.align = Some(AlignItems::Center);
        self
    }

    pub fn items_start(mut self) -> Self {
        self.align = Some(AlignItems::FlexStart);
        self
    }

    pub fn items_end(mut self) -> Self {
        self.align = Some(AlignItems::FlexEnd);
        self
    }

    pub fn justify_center(mut self) -> Self {
        self.justify = Some(JustifyContent::Center);
        self
    }

    pub fn justify_between(mut self) -> Self {
        self.justify = Some(JustifyContent::SpaceBetween);
        self
    }

    pub fn justify_end(mut self) -> Self {
        self.justify = Some(JustifyContent::FlexEnd);
        self
    }

    pub fn wrap(mut self) -> Self {
        self.wrap = Some(FlexWrap::Wrap);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl Styled for Flex {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Flex {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let breakpoint = Breakpoint::current(window, cx);
        let mut element = div().flex().refine_style(&self.style);
        let rtl = crate::theme::direction(cx).is_rtl();
        let direction = self
            .direction
            .resolve(breakpoint)
            .copied()
            .unwrap_or(FlexDirection::Row);
        element = match direction {
            FlexDirection::Row if rtl => element.flex_row_reverse(),
            FlexDirection::Row => element.flex_row(),
            FlexDirection::RowReverse if rtl => element.flex_row(),
            FlexDirection::RowReverse => element.flex_row_reverse(),
            FlexDirection::Column => element.flex_col(),
            FlexDirection::ColumnReverse => element.flex_col_reverse(),
        };
        element = self.gaps.apply(element, breakpoint, cx);
        element = apply_box_spacing(element, &self.padding, &self.margin, breakpoint, cx);
        let horizontal_cross_axis = matches!(
            direction,
            FlexDirection::Column | FlexDirection::ColumnReverse
        );
        element = match self.align {
            Some(AlignItems::Center) => element.items_center(),
            Some(AlignItems::FlexStart) if rtl && horizontal_cross_axis => element.items_end(),
            Some(AlignItems::FlexStart) => element.items_start(),
            Some(AlignItems::FlexEnd) if rtl && horizontal_cross_axis => element.items_start(),
            Some(AlignItems::FlexEnd) => element.items_end(),
            _ => element,
        };
        element = match self.justify {
            Some(JustifyContent::Center) => element.justify_center(),
            Some(JustifyContent::SpaceBetween) => element.justify_between(),
            Some(JustifyContent::FlexEnd) => element.justify_end(),
            _ => element,
        };
        if let Some(FlexWrap::Wrap) = self.wrap {
            element = element.flex_wrap();
        }
        element.children(self.children)
    }
}

/// A grid with equal fractional tracks and auto-placed children.
/// GPUI grid styles also allow direct track placement on its children.
#[derive(IntoElement)]
pub struct Grid {
    columns: Responsive<u16>,
    rows: Responsive<u16>,
    column_tracks: Responsive<Vec<GridTrack>>,
    row_tracks: Responsive<Vec<GridTrack>>,
    auto_columns: Responsive<GridTrack>,
    auto_rows: Responsive<GridTrack>,
    auto_flow: Responsive<GridAutoFlow>,
    justify_items: Responsive<GridItemAlignment>,
    align_items: Responsive<GridItemAlignment>,
    areas: Responsive<GridAreas>,
    gaps: LayoutGaps,
    style: StyleRefinement,
    children: Vec<(GridChild, AnyElement)>,
}

enum GridChild {
    Auto,
    Named(Responsive<SharedString>),
    Span {
        rows: Responsive<u16>,
        columns: Responsive<u16>,
    },
}

impl GridChild {
    fn named_area<'a>(
        &self,
        breakpoint: Breakpoint,
        areas: Option<&'a GridAreas>,
    ) -> Option<&'a (std::ops::Range<i16>, std::ops::Range<i16>)> {
        let Self::Named(names) = self else {
            return None;
        };
        areas?.cells.get(names.resolve(breakpoint)?.as_ref())
    }

    fn placement(&self, breakpoint: Breakpoint, areas: Option<&GridAreas>) -> tracks::CellRequest {
        if let Some((rows, columns)) = self.named_area(breakpoint, areas) {
            tracks::CellRequest::Fixed(tracks::CellPlacement {
                rows: (rows.start - 1) as usize..(rows.end - 1) as usize,
                columns: (columns.start - 1) as usize..(columns.end - 1) as usize,
            })
        } else if let Self::Span { rows, columns } = self {
            let span = |count: &Responsive<u16>| {
                usize::from(count.resolve(breakpoint).copied().unwrap_or(1).max(1))
            };
            tracks::CellRequest::Auto {
                rows: span(rows),
                columns: span(columns),
            }
        } else {
            tracks::CellRequest::default()
        }
    }
}

impl Grid {
    pub fn new() -> Self {
        Self {
            columns: Responsive::default(),
            rows: Responsive::default(),
            column_tracks: Responsive::default(),
            row_tracks: Responsive::default(),
            auto_columns: Responsive::default(),
            auto_rows: Responsive::default(),
            auto_flow: Responsive::default(),
            justify_items: Responsive::default(),
            align_items: Responsive::default(),
            areas: Responsive::default(),
            gaps: LayoutGaps::default(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn columns(mut self, columns: impl Into<Responsive<u16>>) -> Self {
        self.columns = columns.into();
        self
    }

    pub fn rows(mut self, rows: impl Into<Responsive<u16>>) -> Self {
        self.rows = rows.into();
        self
    }

    /// Set fixed, fractional, or intrinsic columns, with optional breakpoint overrides.
    pub fn column_tracks(mut self, tracks: impl Into<Responsive<Vec<GridTrack>>>) -> Self {
        self.column_tracks = tracks.into();
        self
    }

    /// Set fixed, fractional, or intrinsic rows. Fractional rows share free space at a definite
    /// grid height. When column widths can be measured, auto-height rows include spanning content.
    pub fn row_tracks(mut self, tracks: impl Into<Responsive<Vec<GridTrack>>>) -> Self {
        self.row_tracks = tracks.into();
        self
    }

    pub fn auto_columns(mut self, track: impl Into<Responsive<GridTrack>>) -> Self {
        self.auto_columns = track.into();
        self
    }

    pub fn auto_rows(mut self, track: impl Into<Responsive<GridTrack>>) -> Self {
        self.auto_rows = track.into();
        self
    }

    pub fn auto_flow(mut self, flow: impl Into<Responsive<GridAutoFlow>>) -> Self {
        self.auto_flow = flow.into();
        self
    }

    pub fn justify_items(mut self, alignment: impl Into<Responsive<GridItemAlignment>>) -> Self {
        self.justify_items = alignment.into();
        self
    }

    pub fn align_items(mut self, alignment: impl Into<Responsive<GridItemAlignment>>) -> Self {
        self.align_items = alignment.into();
        self
    }

    /// Set a named template using the grid's equal tracks.
    pub fn areas(mut self, areas: impl Into<Responsive<GridAreas>>) -> Self {
        self.areas = areas.into();
        self
    }

    /// Place a child in a named area, or auto-place it when the current template has no match.
    pub fn area(self, name: impl Into<SharedString>, child: impl IntoElement) -> Self {
        self.responsive_area(Responsive::new(name.into()), child)
    }

    /// Select a child's area by viewport breakpoint.
    pub fn responsive_area(
        mut self,
        names: Responsive<SharedString>,
        child: impl IntoElement,
    ) -> Self {
        self.children
            .push((GridChild::Named(names), child.into_any_element()));
        self
    }

    /// Auto-place a child across the given number of rows and columns at each breakpoint.
    pub fn spanning(
        mut self,
        rows: impl Into<Responsive<u16>>,
        columns: impl Into<Responsive<u16>>,
        child: impl IntoElement,
    ) -> Self {
        self.children.push((
            GridChild::Span {
                rows: rows.into(),
                columns: columns.into(),
            },
            child.into_any_element(),
        ));
        self
    }

    pub fn gap(mut self, gap: impl Into<Responsive<Pixels>>) -> Self {
        self.gaps.gap = gap.into().into();
        self
    }

    pub fn row_gap(mut self, gap: impl Into<Responsive<Pixels>>) -> Self {
        self.gaps.row = gap.into().into();
        self
    }

    pub fn column_gap(mut self, gap: impl Into<Responsive<Pixels>>) -> Self {
        self.gaps.column = gap.into().into();
        self
    }

    pub fn spacing_gap(mut self, gap: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.gaps.gap = gap.into();
        self
    }

    pub fn spacing_row_gap(mut self, gap: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.gaps.row = gap.into();
        self
    }

    pub fn spacing_column_gap(mut self, gap: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.gaps.column = gap.into();
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children
            .push((GridChild::Auto, child.into_any_element()));
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children.extend(
            children
                .into_iter()
                .map(|child| (GridChild::Auto, child.into_any_element())),
        );
        self
    }
}

impl Default for Grid {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Grid {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Grid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let breakpoint = Breakpoint::current(window, cx);
        let areas = self.areas.resolve(breakpoint);
        let column_tracks = self
            .column_tracks
            .resolve(breakpoint)
            .filter(|tracks| !tracks.is_empty());
        let row_tracks = self
            .row_tracks
            .resolve(breakpoint)
            .filter(|tracks| !tracks.is_empty());
        let explicit_columns = self.columns.resolve(breakpoint).copied();
        let columns = explicit_columns.or_else(|| areas.map(|areas| areas.columns));
        let auto_columns = self.auto_columns.resolve(breakpoint).copied();
        let auto_rows = self.auto_rows.resolve(breakpoint).copied();
        let auto_flow = self.auto_flow.resolve(breakpoint).copied();
        let custom_auto = auto_columns.is_some() || auto_rows.is_some() || auto_flow.is_some();
        let items = tracks::GridItemPlacement {
            inline: self
                .justify_items
                .resolve(breakpoint)
                .copied()
                .unwrap_or_default(),
            block: self
                .align_items
                .resolve(breakpoint)
                .copied()
                .unwrap_or_default(),
        };
        let has_spans = self
            .children
            .iter()
            .any(|(placement, _)| matches!(placement, GridChild::Span { .. }));
        if column_tracks.is_some()
            || row_tracks.is_some()
            || custom_auto
            || has_spans
            || !items.is_stretched()
        {
            let align_content = self.style.align_content;
            let implicit_column = auto_columns.unwrap_or(if custom_auto {
                GridTrack::Auto
            } else {
                GridTrack::Fraction(1.0)
            });
            let mut columns = column_tracks.cloned().unwrap_or_else(|| {
                let count = if custom_auto {
                    explicit_columns.unwrap_or_default()
                } else {
                    columns.unwrap_or(1)
                };
                vec![GridTrack::Fraction(1.0); usize::from(count)]
            });
            if let Some(areas) = areas {
                columns.resize(
                    columns.len().max(usize::from(areas.columns)),
                    implicit_column,
                );
            }
            let rows = row_tracks.cloned().unwrap_or_else(|| {
                vec![
                    GridTrack::Fraction(1.0);
                    usize::from(self.rows.resolve(breakpoint).copied().unwrap_or_default())
                ]
            });
            let gaps = self
                .gaps
                .resolved(breakpoint, cx)
                .map(|gap| gap.unwrap_or_default());
            let children = self
                .children
                .into_iter()
                .map(|(placement, child)| (placement.placement(breakpoint, areas), child));
            return div()
                .flex()
                .flex_col()
                .refine_style(&self.style)
                .child(
                    tracks::TrackGrid::new(
                        columns,
                        rows,
                        areas.map_or(0, |areas| usize::from(areas.rows)),
                        children,
                        gaps,
                        matches!(self.style.size.height, Some(gpui::Length::Definite(_))),
                        grid_content_size(&self.style, window),
                        tracks::AutomaticTracks {
                            columns: implicit_column,
                            rows: auto_rows,
                            flow: auto_flow.unwrap_or_default(),
                        },
                    )
                    .align_cells(items)
                    .align_rows(align_content),
                )
                .into_any_element();
        }
        let mut grid = div().grid().refine_style(&self.style);
        if let Some(columns) = columns {
            grid = grid.grid_cols(columns);
        }
        if let Some(rows) = self.rows.resolve(breakpoint).copied() {
            grid = grid.grid_rows(rows);
        }
        let children = self.children.into_iter().map(|(placement, child)| {
            let Some((rows, columns)) = placement.named_area(breakpoint, areas) else {
                return child;
            };
            div()
                .grid()
                .grid_cols(1)
                .row_start(rows.start)
                .row_end(rows.end)
                .col_start(columns.start)
                .col_end(columns.end)
                .child(child)
                .into_any_element()
        });
        let grid = self.gaps.apply(grid, breakpoint, cx);
        if crate::theme::direction(cx).is_rtl() {
            mirror::mirror_grid(grid, &self.style, children)
        } else {
            grid.children(children).into_any_element()
        }
    }
}

fn grid_content_size(style: &StyleRefinement, window: &Window) -> gpui::Size<Option<Pixels>> {
    use gpui::{DefiniteLength, Length};

    let rem = window.rem_size();
    let absolute = |length: Option<Length>| match length {
        Some(Length::Definite(DefiniteLength::Absolute(length))) => Some(length.to_pixels(rem)),
        _ => None,
    };
    let outer_size = |preferred, minimum, maximum| {
        let preferred = absolute(preferred)?;
        let preferred = absolute(maximum).map_or(preferred, |max| preferred.min(max));
        Some(absolute(minimum).map_or(preferred, |min| preferred.max(min)))
    };
    let width = outer_size(style.size.width, style.min_size.width, style.max_size.width);
    let height = outer_size(
        style.size.height,
        style.min_size.height,
        style.max_size.height,
    );
    let padding = |length| match length {
        Some(DefiniteLength::Fraction(fraction)) => width.map(|width| width * fraction),
        Some(DefiniteLength::Absolute(length)) => Some(length.to_pixels(rem)),
        None => Some(Pixels::ZERO),
    };
    let inset = |padding_start,
                 padding_end,
                 border_start: Option<gpui::AbsoluteLength>,
                 border_end: Option<gpui::AbsoluteLength>| {
        Some(
            padding(padding_start)?
                + padding(padding_end)?
                + border_start.map_or(Pixels::ZERO, |border| border.to_pixels(rem))
                + border_end.map_or(Pixels::ZERO, |border| border.to_pixels(rem)),
        )
    };
    let horizontal = inset(
        style.padding.left,
        style.padding.right,
        style.border_widths.left,
        style.border_widths.right,
    );
    let vertical = inset(
        style.padding.top,
        style.padding.bottom,
        style.border_widths.top,
        style.border_widths.bottom,
    );
    gpui::size(
        width
            .zip(horizontal)
            .map(|(width, inset)| (width - inset).max(Pixels::ZERO)),
        height
            .zip(vertical)
            .map(|(height, inset)| (height - inset).max(Pixels::ZERO)),
    )
}

/// A Gravity row with 12 equal tracks.
#[derive(IntoElement)]
pub struct Row(Grid);

impl Row {
    pub fn new() -> Self {
        Self(Grid::new().columns(12).flex_shrink_0())
    }

    pub fn gap(self, gap: impl Into<Responsive<Pixels>>) -> Self {
        Self(self.0.gap(gap))
    }

    pub fn row_gap(self, gap: impl Into<Responsive<Pixels>>) -> Self {
        Self(self.0.row_gap(gap))
    }

    pub fn column_gap(self, gap: impl Into<Responsive<Pixels>>) -> Self {
        Self(self.0.column_gap(gap))
    }

    pub fn spacing_gap(self, gap: impl Into<Responsive<LayoutSpacing>>) -> Self {
        Self(self.0.spacing_gap(gap))
    }

    pub fn spacing_row_gap(self, gap: impl Into<Responsive<LayoutSpacing>>) -> Self {
        Self(self.0.spacing_row_gap(gap))
    }

    pub fn spacing_column_gap(self, gap: impl Into<Responsive<LayoutSpacing>>) -> Self {
        Self(self.0.spacing_column_gap(gap))
    }

    pub fn child(self, child: impl IntoElement) -> Self {
        Self(self.0.child(child))
    }

    pub fn children(self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        Self(self.0.children(children))
    }
}

impl Default for Row {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Row {
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}

impl RenderOnce for Row {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.0
    }
}

/// A column within a Gravity Row. An unsized column occupies all 12 tracks.
#[derive(IntoElement, Default)]
pub struct Col {
    span: Responsive<u16>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Col {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn span(mut self, span: impl Into<Responsive<u16>>) -> Self {
        self.span = span.into();
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Styled for Col {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Col {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let span = self
            .span
            .resolve(Breakpoint::current(window, cx))
            .copied()
            .unwrap_or(12);
        let mut col = div().min_w_0();
        col.style().grid_location_mut().column =
            GridPlacement::Auto..GridPlacement::Span(span.clamp(1, 12));
        col.refine_style(&self.style).children(self.children)
    }
}

/// A centered container with a maximum width and horizontal padding
/// (Gravity `Container`).
#[derive(IntoElement)]
pub struct Container {
    width: Option<ContainerWidth>,
    gutter: Option<Responsive<LayoutSpacing>>,
    row_gap: Option<Responsive<LayoutSpacing>>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

enum ContainerWidth {
    Pixels(Pixels),
    Breakpoint(Breakpoint),
}

impl Container {
    pub fn new() -> Self {
        Self {
            width: Some(ContainerWidth::Pixels(px(1280.0))),
            gutter: Some(spacing::X4.into()),
            row_gap: Some(Responsive::default()),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Use Gravity’s fluid width and responsive gutters from the active LayoutProvider.
    pub fn responsive() -> Self {
        Self {
            width: None,
            gutter: None,
            row_gap: None,
            ..Self::new()
        }
    }

    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(ContainerWidth::Pixels(width.into()));
        self
    }

    /// Cap the content at a breakpoint width, excluding fixed padding and borders.
    pub fn size(mut self, breakpoint: Breakpoint) -> Self {
        self.width = Some(ContainerWidth::Breakpoint(breakpoint));
        self
    }

    pub fn gutter(mut self, gutter: impl Into<Pixels>) -> Self {
        let gutter: Pixels = gutter.into();
        self.gutter = Some(gutter.into());
        self
    }

    pub fn responsive_gutter(mut self, gutter: Responsive<Pixels>) -> Self {
        self.gutter = Some(gutter.into());
        self
    }

    /// Set the space between adjacent direct children that are Gravity rows.
    pub fn row_gap(mut self, gap: impl Into<Responsive<Pixels>>) -> Self {
        self.row_gap = Some(gap.into().into());
        self
    }

    pub fn spacing_gutter(mut self, gutter: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.gutter = Some(gutter.into());
        self
    }

    pub fn spacing_row_gap(mut self, gap: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.row_gap = Some(gap.into());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for Container {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Container {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Container {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let breakpoints = layout_breakpoints(cx);
        let breakpoint = breakpoints.at(window.viewport_size().width);
        let (default_gutter, default_row_gap) = container_spacing(cx, breakpoint);
        let resolve = |prop: Option<Responsive<LayoutSpacing>>, default| {
            prop.map_or(default, |prop| prop.resolve(breakpoint).copied())
                .map(|value| value.resolve(cx))
                .unwrap_or_default()
        };
        let gutter = resolve(self.gutter, default_gutter);
        let mut container = div().w_full().mx_auto().px(gutter);
        if let Some(width) = self.width {
            container = container.max_w(match width {
                ContainerWidth::Pixels(width) => width,
                ContainerWidth::Breakpoint(size) => {
                    let rem = window.rem_size();
                    let viewport = window.viewport_size().width.into();
                    let padding = |side: Option<gpui::DefiniteLength>| {
                        side.unwrap_or(gutter.into()).to_pixels(viewport, rem)
                    };
                    let border = |side: Option<gpui::AbsoluteLength>| {
                        side.unwrap_or_default().to_pixels(rem)
                    };
                    breakpoints.minimum(size)
                        + padding(self.style.padding.left)
                        + padding(self.style.padding.right)
                        + border(self.style.border_widths.left)
                        + border(self.style.border_widths.right)
                }
            });
        }
        let mut previous_row = false;
        let row_gap = resolve(self.row_gap, default_row_gap);
        let children = self.children.into_iter().map(move |mut child| {
            let is_row = child
                .downcast_mut::<<Row as IntoElement>::Element>()
                .is_some();
            let add_gap = is_row && previous_row && row_gap > Pixels::ZERO;
            previous_row = is_row;
            if add_gap {
                div().pt(row_gap).child(child).into_any_element()
            } else {
                child
            }
        });
        container.refine_style(&self.style).children(children)
    }
}

/// A plain styled box (Gravity `Box`).
///
/// Named `LayoutBox` so that importing the prelude does not shadow `std::boxed::Box`.
#[derive(IntoElement, Default)]
pub struct LayoutBox {
    style: StyleRefinement,
    padding: SpacingInsets,
    margin: SpacingInsets,
    children: Vec<AnyElement>,
}

impl LayoutBox {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn padding(mut self, value: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.padding.all = value.into();
        self
    }

    pub fn padding_inline(mut self, value: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.padding.inline = value.into();
        self
    }

    pub fn padding_block(mut self, value: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.padding.block = value.into();
        self
    }

    pub fn margin(mut self, value: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.margin.all = value.into();
        self
    }

    pub fn margin_inline(mut self, value: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.margin.inline = value.into();
        self
    }

    pub fn margin_block(mut self, value: impl Into<Responsive<LayoutSpacing>>) -> Self {
        self.margin.block = value.into();
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Styled for LayoutBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for LayoutBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let breakpoint = Breakpoint::current(window, cx);
        let element = div().refine_style(&self.style);
        apply_box_spacing(element, &self.padding, &self.margin, breakpoint, cx)
            .children(self.children)
    }
}

/// Shorthand for a Gravity-styled section header/title block used by the gallery and examples.
pub fn section_label(text: impl Into<gpui::SharedString>, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .text_size(theme.typography.subheader_1.font_size)
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme.color.text_secondary)
        .child(text.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gravity_breakpoints_activate_at_their_minimum_width() {
        let breakpoints = LayoutBreakpoints::default();
        for (lower, higher) in Breakpoint::ALL
            .into_iter()
            .zip(Breakpoint::ALL.into_iter().skip(1))
        {
            let threshold = breakpoints.minimum(higher);
            assert_eq!(breakpoints.at(threshold - px(1.0)), lower);
            assert_eq!(breakpoints.at(threshold), higher);
        }
        let custom = LayoutBreakpoints::new([0, 500, 700, 900, 1100, 1250, 1800]);
        assert_eq!(custom.at(px(900.0)), Breakpoint::L);
        assert_eq!(custom.minimum(Breakpoint::L), px(900.0));
    }

    #[test]
    fn mobile_first_values_carry_forward_including_zero() {
        let values = Responsive::default()
            .at(Breakpoint::S, px(4.0))
            .at(Breakpoint::L, px(0.0));
        assert_eq!(values.resolve(Breakpoint::Xs), None);
        assert_eq!(values.resolve(Breakpoint::M), Some(&px(4.0)));
        assert_eq!(values.resolve(Breakpoint::X3l), Some(&px(0.0)));
    }
}
