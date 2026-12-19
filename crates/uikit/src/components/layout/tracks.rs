use std::{collections::HashSet, ops::Range};

use gpui::{
    AlignContent, AlignItems, AnyElement, App, AvailableSpace, Bounds, Display, Element, ElementId,
    FlexDirection, FlexWrap, GlobalElementId, InspectorElementId, JustifyContent, LayoutId, Pixels,
    Point, Position, Size, Style, Window, point, relative, size,
};

mod intrinsic;

use intrinsic::{
    Contribution, TrackPercentage, TrackSize, definite_sizes, intrinsic_sizes,
    needs_intrinsic_size, normalize_relative_tracks, percentage, track_sizes,
};

/// A track in a responsive Grid template.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridTrack {
    /// A pixel width or height.
    Fixed(Pixels),
    /// A percentage of the grid's content box. Use `25.0` for 25%.
    Percent(f32),
    /// A share of the space remaining after fixed tracks and gaps.
    Fraction(f32),
    /// Grow from the minimum to preferred content size, then stretch into remaining space.
    Auto,
    /// The smallest intrinsic contribution of the cells in this track.
    MinContent,
    /// The preferred size of content without wrapping.
    MaxContent,
    /// Grow toward the preferred content size up to a pixel limit, respecting the minimum.
    FitContent(Pixels),
    /// A track with independent minimum and maximum sizing functions.
    MinMax(GridTrackBreadth, GridTrackMax),
}

/// A fixed or intrinsic track breadth used by `minmax()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridTrackBreadth {
    /// A pixel width or height.
    Fixed(Pixels),
    /// A percentage of the content box. Use `25.0` for 25%.
    Percent(f32),
    /// The automatic content contribution.
    Auto,
    /// The smallest intrinsic contribution.
    MinContent,
    /// The preferred size of unwrapped content.
    MaxContent,
}

/// The maximum breadth of a `minmax()` track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridTrackMax {
    /// A fixed or intrinsic maximum.
    Breadth(GridTrackBreadth),
    /// A fractional maximum that can use the remaining space.
    Fraction(f32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridAutoFlow {
    #[default]
    Row,
    Column,
    RowDense,
    ColumnDense,
}

impl GridAutoFlow {
    fn is_column(self) -> bool {
        matches!(self, Self::Column | Self::ColumnDense)
    }

    fn is_dense(self) -> bool {
        matches!(self, Self::RowDense | Self::ColumnDense)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridItemAlignment {
    #[default]
    Stretch,
    Start,
    Center,
    End,
}

#[derive(Clone, Copy, Default)]
pub(super) struct GridItemPlacement {
    pub inline: GridItemAlignment,
    pub block: GridItemAlignment,
}

#[derive(Clone, Copy)]
struct CellAlignment {
    items: GridItemPlacement,
    rtl: bool,
    preserve_intrinsic_size: bool,
}

impl GridItemPlacement {
    pub fn is_stretched(self) -> bool {
        self.inline == GridItemAlignment::Stretch && self.block == GridItemAlignment::Stretch
    }

    fn apply(self, style: &mut Style, rtl: bool) {
        use GridItemAlignment::{Center, End, Start, Stretch};
        style.align_items = Some(match self.block {
            Stretch => AlignItems::Stretch,
            Start => AlignItems::Start,
            Center => AlignItems::Center,
            End => AlignItems::End,
        });
        if self.inline == Stretch {
            if rtl {
                style.display = Display::Flex;
                style.flex_direction = FlexDirection::Column;
                style.flex_wrap = FlexWrap::WrapReverse;
                style.align_items = Some(AlignItems::Stretch);
                style.justify_content = Some(match self.block {
                    Center => JustifyContent::Center,
                    End => JustifyContent::End,
                    _ => JustifyContent::Start,
                });
            }
            return;
        }
        style.display = Display::Flex;
        style.flex_direction = FlexDirection::Row;
        style.justify_content = Some(match (self.inline, rtl) {
            (Center, _) => JustifyContent::Center,
            (End, false) | (Start, true) => JustifyContent::End,
            _ => JustifyContent::Start,
        });
    }

    fn overflow_offset(
        self,
        slot: Bounds<Pixels>,
        child: Bounds<Pixels>,
        rtl: bool,
    ) -> Point<Pixels> {
        // Flex layout can leave the overflowing grid item at the start of its cell.
        fn adjustment(
            free: Pixels,
            current: Pixels,
            alignment: GridItemAlignment,
            reverse: bool,
        ) -> Pixels {
            if free >= Pixels::ZERO {
                return Pixels::ZERO;
            }
            use GridItemAlignment::{Center, End, Start, Stretch};
            let desired = match (alignment, reverse) {
                (Center, _) => free / 2.0,
                (End, false) | (Start | Stretch, true) => free,
                _ => Pixels::ZERO,
            };
            desired - current
        }

        point(
            adjustment(
                slot.size.width - child.size.width,
                child.left() - slot.left(),
                self.inline,
                rtl,
            ),
            adjustment(
                slot.size.height - child.size.height,
                child.top() - slot.top(),
                self.block,
                false,
            ),
        )
    }
}

pub(super) struct AutomaticTracks {
    pub columns: GridTrack,
    pub rows: Option<GridTrack>,
    pub flow: GridAutoFlow,
}

impl From<GridTrackBreadth> for GridTrackMax {
    fn from(breadth: GridTrackBreadth) -> Self {
        Self::Breadth(breadth)
    }
}

impl GridTrack {
    /// Construct a CSS-style `minmax()` track. Percentages use whole percent units.
    pub fn minmax(minimum: GridTrackBreadth, maximum: impl Into<GridTrackMax>) -> Self {
        Self::MinMax(minimum, maximum.into())
    }

    fn uses_percentage(self) -> bool {
        matches!(
            self,
            Self::Percent(_)
                | Self::MinMax(GridTrackBreadth::Percent(_), _)
                | Self::MinMax(_, GridTrackMax::Breadth(GridTrackBreadth::Percent(_)))
        )
    }

    fn needs_solver(self) -> bool {
        matches!(self, Self::Percent(_) | Self::MinMax(_, _))
    }

    fn is_fractional(self) -> bool {
        self.fraction().is_some()
    }

    fn fraction(self) -> Option<f32> {
        match self {
            Self::Fraction(share) | Self::MinMax(_, GridTrackMax::Fraction(share)) => Some(share),
            _ => None,
        }
    }

    fn stretches(self) -> bool {
        matches!(
            self,
            Self::Auto | Self::MinMax(_, GridTrackMax::Breadth(GridTrackBreadth::Auto))
        )
    }
}

#[derive(Clone)]
pub(super) struct CellPlacement {
    pub rows: Range<usize>,
    pub columns: Range<usize>,
}

#[derive(Clone)]
pub(super) enum CellRequest {
    Fixed(CellPlacement),
    Auto { rows: usize, columns: usize },
}

impl Default for CellRequest {
    fn default() -> Self {
        Self::Auto {
            rows: 1,
            columns: 1,
        }
    }
}

impl CellPlacement {
    fn cells(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.rows
            .clone()
            .flat_map(|row| self.columns.clone().map(move |column| (row, column)))
    }

    fn overlaps(&self, other: &Self) -> bool {
        self.rows.start < other.rows.end
            && other.rows.start < self.rows.end
            && self.columns.start < other.columns.end
            && other.columns.start < self.columns.end
    }
}

struct TrackCell {
    child: AnyElement,
    placement: CellPlacement,
}

pub(super) struct TrackGrid {
    columns: Vec<GridTrack>,
    rows: Vec<GridTrack>,
    minimum_rows: usize,
    cells: Vec<TrackCell>,
    gaps: Size<Pixels>,
    definite_height: bool,
    content_size: Size<Option<Pixels>>,
    items: GridItemPlacement,
    align_rows: AlignContent,
}

impl TrackGrid {
    pub(super) fn new(
        columns: Vec<GridTrack>,
        mut rows: Vec<GridTrack>,
        minimum_rows: usize,
        children: impl IntoIterator<Item = (CellRequest, AnyElement)>,
        gaps: Size<Pixels>,
        definite_height: bool,
        content_size: Size<Option<Pixels>>,
        automatic: AutomaticTracks,
    ) -> Self {
        let children: Vec<_> = children.into_iter().collect();
        let placements: Vec<_> = children.iter().map(|(at, _)| at.clone()).collect();
        let columns_count = placements
            .iter()
            .map(|at| match at {
                CellRequest::Fixed(at) => at.columns.end,
                CellRequest::Auto { columns, .. } if !automatic.flow.is_column() => *columns,
                _ => 0,
            })
            .max()
            .unwrap_or_default()
            .max(columns.len())
            .max(1);
        let rows_count = placements
            .iter()
            .map(|at| match at {
                CellRequest::Fixed(at) => at.rows.end,
                CellRequest::Auto { rows, .. } if automatic.flow.is_column() => *rows,
                _ => 0,
            })
            .max()
            .unwrap_or_default()
            .max(rows.len())
            .max(minimum_rows)
            .max(1);
        let lanes = if automatic.flow.is_column() {
            rows_count
        } else {
            columns_count
        };
        let cells: Vec<_> = placements_with_auto(placements, lanes, automatic.flow)
            .into_iter()
            .zip(children)
            .map(|(placement, (_, child))| TrackCell { child, placement })
            .collect();
        let mut columns = columns;
        let column_end = cells
            .iter()
            .map(|cell| cell.placement.columns.end)
            .max()
            .unwrap_or_default();
        columns.resize(columns_count.max(column_end), automatic.columns);
        if let Some(implicit_row) = automatic.rows {
            let row_end = cells
                .iter()
                .map(|cell| cell.placement.rows.end)
                .max()
                .unwrap_or_default();
            rows.resize(rows.len().max(minimum_rows).max(row_end), implicit_row);
        }
        Self {
            columns,
            rows,
            minimum_rows,
            cells,
            gaps,
            definite_height,
            content_size,
            items: GridItemPlacement::default(),
            align_rows: AlignContent::Stretch,
        }
    }

    pub(super) fn align_cells(mut self, items: GridItemPlacement) -> Self {
        self.items = items;
        self
    }

    pub(super) fn align_rows(mut self, alignment: Option<AlignContent>) -> Self {
        self.align_rows = alignment.unwrap_or(AlignContent::Stretch);
        self
    }
}

fn placements_with_auto(
    placements: Vec<CellRequest>,
    lanes: usize,
    flow: GridAutoFlow,
) -> Vec<CellPlacement> {
    let mut spans: Vec<_> = placements
        .iter()
        .filter_map(|at| match at {
            CellRequest::Fixed(at) => Some(at.clone()),
            CellRequest::Auto { .. } => None,
        })
        .collect();
    let mut occupied = HashSet::new();
    let mut cursor = 0;
    placements
        .into_iter()
        .map(|request| {
            let (rows, columns) = match request {
                CellRequest::Fixed(at) => return at,
                CellRequest::Auto { rows, columns } => (rows, columns),
            };
            if flow.is_dense() {
                cursor = 0;
            }
            let lane_span = if flow.is_column() { rows } else { columns };
            loop {
                let (line, position) = (cursor / lanes, cursor % lanes);
                if position + lane_span > lanes {
                    cursor += lanes - position;
                    continue;
                }
                cursor += 1;
                let (row, column) = if flow.is_column() {
                    (position, line)
                } else {
                    (line, position)
                };
                let at = CellPlacement {
                    rows: row..row + rows,
                    columns: column..column + columns,
                };
                let hits_single = if rows * columns <= occupied.len() {
                    at.cells().any(|cell| occupied.contains(&cell))
                } else {
                    occupied
                        .iter()
                        .any(|(row, column)| at.rows.contains(row) && at.columns.contains(column))
                };
                if hits_single || spans.iter().any(|span| at.overlaps(span)) {
                    continue;
                }
                if rows == 1 && columns == 1 {
                    occupied.insert((row, column));
                } else {
                    spans.push(at.clone());
                }
                return at;
            }
        })
        .collect()
}

fn sum_pixels(values: impl Iterator<Item = Pixels>) -> Pixels {
    values.fold(Pixels::ZERO, |total, value| total + value)
}

fn column_slot(
    tracks: &[TrackSize],
    gap: Pixels,
    child: Option<LayoutId>,
    fixed_row_height: bool,
    alignment: Option<CellAlignment>,
    window: &mut Window,
    cx: &mut App,
) -> LayoutId {
    let gaps = gap * tracks.len().saturating_sub(1) as f32;
    let minimum = gaps + sum_pixels(tracks.iter().map(|track| track.minimum));
    let preferred = gaps + sum_pixels(tracks.iter().map(|track| track.preferred));
    let share = tracks.iter().map(|track| track.fraction).sum();
    let basis = if tracks.len() == 1 && share > 0.0 && !tracks[0].stretch {
        Pixels::ZERO
    } else {
        preferred
    };
    let mut style = Style {
        display: Display::Grid,
        grid_cols: Some(gpui::GridTemplate {
            repeat: 1,
            min_size: Default::default(),
        }),
        grid_rows: fixed_row_height.then_some(gpui::GridTemplate {
            repeat: 1,
            min_size: Default::default(),
        }),
        flex_basis: basis.into(),
        flex_grow: share,
        flex_shrink: if preferred > minimum { 1.0 } else { 0.0 },
        ..Style::default()
    };
    style.min_size.width = minimum.into();
    if let [track] = tracks
        && let Some(percentage) = track.percentage
    {
        let (minimum, basis) = match percentage {
            TrackPercentage::Fixed(percent) => (relative(percent).into(), relative(percent).into()),
            TrackPercentage::Minimum(percent) => (relative(percent).into(), Pixels::ZERO.into()),
        };
        style.flex_basis = basis;
        style.min_size.width = minimum;
        style.flex_shrink = 0.0;
    }
    layout_cell(style, child, alignment, window, cx)
}

fn relative_column_slot(
    tracks: &[TrackSize],
    gap: Pixels,
    child: LayoutId,
    alignment: Option<CellAlignment>,
    window: &mut Window,
    cx: &mut App,
) -> Option<(LayoutId, LayoutId)> {
    if tracks.len() < 2 || !tracks.iter().any(|track| track.percentage.is_some()) {
        return None;
    }
    let mut fixed = gap * (tracks.len() - 1) as f32;
    let mut percent = 0.0;
    let mut percent_minimum = 0.0;
    let mut fraction = 0.0;
    let mut flexible_tracks = 0;
    for track in tracks {
        match track.percentage {
            Some(TrackPercentage::Fixed(value)) => percent += value,
            Some(TrackPercentage::Minimum(value)) if track.fraction == 0.0 => percent += value,
            Some(TrackPercentage::Minimum(value)) => percent_minimum += value,
            None if track.minimum == track.preferred
                && (track.stretch || track.fraction == 0.0) =>
            {
                fixed += track.minimum;
            }
            None if !track.stretch && track.preferred == Pixels::ZERO => {}
            None => return None,
        }
        fraction += track.fraction;
        flexible_tracks += usize::from(track.fraction > 0.0);
    }
    if percent_minimum > 0.0 && flexible_tracks > 1 {
        return None;
    }

    // Flex reserves the fixed width while the negative margin includes it in the measured cell.
    let mut cell_style = Style {
        display: Display::Grid,
        grid_cols: Some(gpui::GridTemplate {
            repeat: 1,
            min_size: Default::default(),
        }),
        flex_grow: 1.0,
        ..Style::default()
    };
    cell_style.margin.right = (-fixed).into();
    let cell = layout_cell(cell_style, Some(child), alignment, window, cx);
    let mut slot = Style {
        display: Display::Flex,
        flex_direction: FlexDirection::Column,
        flex_basis: relative(percent).into(),
        flex_grow: fraction,
        flex_shrink: 0.0,
        ..Style::default()
    };
    slot.min_size.width = relative(percent + percent_minimum).into();
    slot.margin.right = fixed.into();
    Some((window.request_layout(slot, [cell], cx), cell))
}

fn row_style(
    track: GridTrack,
    gap: Pixels,
    definite_height: bool,
    auto_growth: f32,
    rtl: bool,
) -> Style {
    let mut style = Style {
        display: Display::Flex,
        flex_direction: if rtl {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        },
        align_items: Some(AlignItems::Stretch),
        flex_shrink: 0.0,
        ..Style::default()
    };
    style.gap.width = gap.into();
    match track {
        GridTrack::Fixed(height) => style.size.height = height.max(Pixels::ZERO).into(),
        GridTrack::Percent(percent) if definite_height => {
            style.size.height = relative(percentage(percent)).into();
        }
        GridTrack::MinMax(minimum, GridTrackMax::Fraction(share))
            if definite_height && share.is_finite() =>
        {
            style.min_size.height = match minimum {
                GridTrackBreadth::Fixed(size) => size.max(Pixels::ZERO).into(),
                GridTrackBreadth::Percent(percent) => relative(percentage(percent)).into(),
                _ => return style,
            };
            style.flex_basis = Pixels::ZERO.into();
            style.flex_grow = share.max(0.0);
        }
        GridTrack::Fraction(share) if definite_height && share.is_finite() => {
            style.flex_basis = Pixels::ZERO.into();
            style.min_size.height = Pixels::ZERO.into();
            style.flex_grow = share.max(0.0);
        }
        GridTrack::MinMax(minimum, GridTrackMax::Breadth(GridTrackBreadth::Auto)) => {
            match minimum {
                GridTrackBreadth::Fixed(size) => {
                    style.min_size.height = size.max(Pixels::ZERO).into();
                }
                GridTrackBreadth::Percent(percent) if definite_height => {
                    style.min_size.height = relative(percentage(percent)).into();
                }
                _ => {}
            }
            style.flex_grow = auto_growth;
        }
        GridTrack::Auto => style.flex_grow = auto_growth,
        _ => {}
    }
    style
}

fn spanning_slot(
    child: LayoutId,
    alignment: Option<CellAlignment>,
    window: &mut Window,
    cx: &mut App,
) -> LayoutId {
    let style = Style {
        display: Display::Grid,
        grid_cols: Some(gpui::GridTemplate {
            repeat: 1,
            min_size: Default::default(),
        }),
        grid_rows: Some(gpui::GridTemplate {
            repeat: 1,
            min_size: Default::default(),
        }),
        size: size(relative(1.0).into(), relative(1.0).into()),
        ..Style::default()
    };
    layout_cell(style, Some(child), alignment, window, cx)
}

fn layout_cell(
    mut style: Style,
    mut child: Option<LayoutId>,
    alignment: Option<CellAlignment>,
    window: &mut Window,
    cx: &mut App,
) -> LayoutId {
    if let Some(CellAlignment {
        items,
        rtl,
        preserve_intrinsic_size,
    }) = alignment
    {
        items.apply(&mut style, rtl);
        if preserve_intrinsic_size {
            let content = if items.inline == GridItemAlignment::Stretch {
                Style {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    flex_wrap: FlexWrap::WrapReverse,
                    flex_shrink: 0.0,
                    ..Style::default()
                }
            } else {
                Style {
                    display: Display::Grid,
                    grid_cols: Some(gpui::GridTemplate {
                        repeat: 1,
                        min_size: Default::default(),
                    }),
                    grid_rows: Some(gpui::GridTemplate {
                        repeat: 1,
                        min_size: Default::default(),
                    }),
                    ..Style::default()
                }
            };
            child = child.map(|child| window.request_layout(content, [child], cx));
        }
    }
    window.request_layout(style, child, cx)
}

fn measure_slot(child: LayoutId, window: &mut Window, cx: &mut App) -> LayoutId {
    let mut style = Style {
        display: Display::Flex,
        flex_direction: FlexDirection::Column,
        ..Style::default()
    };
    style.size.width = relative(1.0).into();
    window.request_layout(style, [child], cx)
}

fn measure(
    slot: LayoutId,
    width: AvailableSpace,
    window: &mut Window,
    cx: &mut App,
) -> Size<Pixels> {
    window.compute_layout(slot, size(width, AvailableSpace::MaxContent), cx);
    window.layout_bounds(slot).size
}

struct SizedTracks {
    columns: Vec<TrackSize>,
    rows: Vec<GridTrack>,
    intrinsic_height: Option<Pixels>,
}

impl TrackGrid {
    fn cell_alignment(
        &self,
        at: &CellPlacement,
        child: LayoutId,
        tracks: &SizedTracks,
        rtl: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<CellAlignment> {
        let items = self.items;
        if items.is_stretched() {
            return None;
        }
        let preserve_intrinsic_size = if items.inline != GridItemAlignment::Stretch {
            let columns = &tracks.columns[at.columns.clone()];
            columns.iter().all(|track| {
                track.fraction == 0.0
                    && track.percentage.is_none()
                    && track.minimum == track.preferred
            }) && {
                let width = sum_pixels(columns.iter().map(|track| track.preferred))
                    + self.gaps.width * columns.len().saturating_sub(1) as f32;
                let slot = measure_slot(child, window, cx);
                measure(slot, AvailableSpace::MinContent, window, cx).width > width
            }
        } else if rtl {
            let height = at.rows.clone().try_fold(Pixels::ZERO, |total, row| {
                match tracks.rows.get(row)? {
                    GridTrack::Fixed(height) => Some(total + *height),
                    _ => None,
                }
            });
            height.is_some_and(|height| {
                let height = height + self.gaps.height * at.rows.len().saturating_sub(1) as f32;
                let slot = measure_slot(child, window, cx);
                measure(slot, AvailableSpace::MaxContent, window, cx).height > height
            })
        } else {
            false
        };
        Some(CellAlignment {
            items,
            rtl,
            preserve_intrinsic_size,
        })
    }

    fn size_tracks(
        &self,
        child_layouts: &[LayoutId],
        row_count: usize,
        content_size: Size<Option<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) -> SizedTracks {
        let available_width = content_size.width;
        let available_height = content_size.height;
        let column_needs_content = |track| needs_intrinsic_size(track, available_width);
        let measure_columns = self.columns.iter().copied().any(column_needs_content);
        let measure_rows = self
            .rows
            .iter()
            .copied()
            .any(|track| needs_intrinsic_size(track, available_height))
            || (available_height.is_some() && row_count > self.rows.len())
            || (!self.definite_height
                && (self.rows.iter().any(|track| track.is_fractional())
                    || self.cells.iter().any(|cell| cell.placement.rows.len() > 1)));
        let solve_columns = measure_columns
            || measure_rows
            || self.columns.iter().any(|track| track.needs_solver());
        let solve_rows = measure_rows
            || self.rows.iter().any(|track| track.needs_solver())
            || (available_height.is_some() && self.rows.iter().any(|track| track.is_fractional()));
        let slots: Vec<_> = if measure_columns || measure_rows {
            child_layouts
                .iter()
                .map(|&child| measure_slot(child, window, cx))
                .collect()
        } else {
            Vec::new()
        };
        let contributions: Vec<_> = self
            .cells
            .iter()
            .zip(&slots)
            .filter(|(cell, _)| {
                self.columns[cell.placement.columns.clone()]
                    .iter()
                    .copied()
                    .any(column_needs_content)
            })
            .map(|(cell, &slot)| Contribution {
                span: cell.placement.columns.clone(),
                minimum: measure(slot, AvailableSpace::MinContent, window, cx).width,
                preferred: measure(slot, AvailableSpace::MaxContent, window, cx).width,
            })
            .collect();
        let mut columns = track_sizes(
            &self.columns,
            available_width,
            self.gaps.width,
            &contributions,
        );
        let widths = solve_columns
            .then(|| {
                available_width
                    .map(|width| definite_sizes(&columns, width, self.gaps.width, true))
                    .or_else(|| {
                        columns
                            .iter()
                            .all(|track| {
                                track.fraction == 0.0
                                    && track.percentage.is_none()
                                    && !track.stretch
                                    && track.minimum == track.preferred
                            })
                            .then(|| columns.iter().map(|track| track.preferred).collect())
                    })
            })
            .flatten();
        if let Some(widths) = &widths {
            columns = widths.iter().copied().map(TrackSize::fixed).collect();
        } else if solve_columns {
            if self
                .rows
                .iter()
                .all(|row| !matches!(row, GridTrack::Fixed(_)))
                && self.cells.iter().any(|cell| {
                    let at = &cell.placement;
                    let span = &columns[at.columns.clone()];
                    at.rows.len() == 1
                        && span.iter().filter(|track| track.fraction > 0.0).count() > 1
                        && span.iter().any(|track| {
                            matches!(track.percentage, Some(TrackPercentage::Minimum(_)))
                        })
                })
            {
                normalize_relative_tracks(&mut columns, self.gaps.width);
            }
            let fraction_sum: f32 = columns.iter().map(|track| track.fraction).sum();
            let auto_count = columns.iter().filter(|track| track.stretch).count();
            let auto_fraction = (1.0 - fraction_sum).max(0.0) / auto_count.max(1) as f32;
            for column in columns.iter_mut().filter(|track| track.stretch) {
                column.fraction = auto_fraction;
            }
        }
        let mut result = SizedTracks {
            columns,
            rows: self.rows.clone(),
            intrinsic_height: None,
        };
        if !solve_rows || (self.definite_height && available_height.is_none()) {
            return result;
        }
        let contributions = match widths {
            Some(widths) if measure_rows => self
                .cells
                .iter()
                .zip(&slots)
                .map(|(cell, &slot)| {
                    let covered = &widths[cell.placement.columns.clone()];
                    let width = sum_pixels(covered.iter().copied())
                        + self.gaps.width * covered.len().saturating_sub(1) as f32;
                    let height = measure(slot, AvailableSpace::Definite(width), window, cx).height;
                    Contribution {
                        span: cell.placement.rows.clone(),
                        minimum: height,
                        preferred: height,
                    }
                })
                .collect::<Vec<_>>(),
            _ if !measure_rows => Vec::new(),
            _ => return result,
        };
        let mut row_tracks = self.rows.clone();
        row_tracks.resize(row_count, GridTrack::Auto);
        let rows = track_sizes(
            &row_tracks,
            available_height,
            self.gaps.height,
            &contributions,
        );
        let heights = if let Some(height) = available_height {
            definite_sizes(
                &rows,
                height,
                self.gaps.height,
                self.align_rows == AlignContent::Stretch,
            )
        } else {
            let heights = intrinsic_sizes(&rows, &contributions, self.gaps.height);
            if row_tracks.iter().any(|track| track.uses_percentage()) {
                let height = sum_pixels(heights.iter().copied())
                    + self.gaps.height * heights.len().saturating_sub(1) as f32;
                result.intrinsic_height = Some(height);
                let resolved =
                    track_sizes(&row_tracks, Some(height), self.gaps.height, &contributions);
                definite_sizes(
                    &resolved,
                    height,
                    self.gaps.height,
                    self.align_rows == AlignContent::Stretch,
                )
            } else {
                heights
            }
        };
        result.rows = heights.into_iter().map(GridTrack::Fixed).collect();
        result
    }
}

pub(super) struct TrackLayout {
    columns: Vec<LayoutId>,
    rows: Vec<LayoutId>,
    spanning: Vec<Option<LayoutId>>,
    aligned: Vec<Option<(LayoutId, LayoutId)>>,
    rtl: bool,
    deferred_cells: Vec<LayoutId>,
}

impl Element for TrackGrid {
    type RequestLayoutState = TrackLayout;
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
    ) -> (LayoutId, TrackLayout) {
        let rtl = crate::theme::direction(cx).is_rtl();
        let child_layouts: Vec<_> = self
            .cells
            .iter_mut()
            .map(|cell| cell.child.request_layout(window, cx))
            .collect();
        let (node, mut layout) =
            self.layout_tracks(&child_layouts, self.content_size, rtl, window, cx);
        if self.needs_parent_height() {
            layout.deferred_cells = child_layouts;
        }
        (node, layout)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut TrackLayout,
        window: &mut Window,
        cx: &mut App,
    ) {
        let child_layouts = std::mem::take(&mut layout.deferred_cells);
        if child_layouts.is_empty() {
            self.prepaint_cells(layout, window, cx);
        } else {
            // Prepaint is the first point where GPUI exposes the parent's allocated content box.
            let (node, resolved) = self.layout_tracks(
                &child_layouts,
                bounds.size.map(Some),
                layout.rtl,
                window,
                cx,
            );
            window.compute_layout(node, bounds.size.into(), cx);
            window.with_absolute_element_offset(bounds.origin, |window| {
                self.prepaint_cells(&resolved, window, cx);
            });
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut TrackLayout,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for cell in &mut self.cells {
            cell.child.paint(window, cx);
        }
    }
}

impl TrackGrid {
    fn needs_parent_height(&self) -> bool {
        if !self.definite_height || self.content_size.height.is_some() {
            return false;
        }
        let relative_auto_min = self.rows.iter().any(|track| {
            matches!(
                track,
                GridTrack::MinMax(
                    GridTrackBreadth::Percent(_),
                    GridTrackMax::Breadth(GridTrackBreadth::Auto)
                )
            )
        });
        let fractions: f32 = self
            .rows
            .iter()
            .filter_map(|track| track.fraction())
            .filter(|factor| factor.is_finite() && *factor > 0.0)
            .sum();
        relative_auto_min
            || (self.align_rows != AlignContent::Stretch && fractions > 0.0 && fractions < 1.0)
    }

    fn layout_tracks(
        &self,
        child_layouts: &[LayoutId],
        content_size: Size<Option<Pixels>>,
        rtl: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, TrackLayout) {
        let count = self
            .cells
            .iter()
            .map(|cell| cell.placement.rows.end)
            .max()
            .unwrap_or_default()
            .max(self.rows.len())
            .max(self.minimum_rows);
        let mut cells_by_row = vec![Vec::new(); count];
        let mut spanning = vec![None; self.cells.len()];
        let mut aligned = if !self.items.is_stretched() {
            vec![None; self.cells.len()]
        } else {
            Vec::new()
        };
        let mut occupied = HashSet::new();
        let sized_tracks = self.size_tracks(child_layouts, count, content_size, window, cx);
        let column_tracks = &sized_tracks.columns;
        let row_tracks = &sized_tracks.rows;
        let fraction: f32 = column_tracks.iter().map(|track| track.fraction).sum();
        let has_unused_column_space = fraction > 0.0
            && fraction < 1.0
            && self.gaps.width > Pixels::ZERO
            && column_tracks.iter().all(|track| {
                track.fraction == 0.0
                    || (track.minimum == Pixels::ZERO
                        && !track.stretch
                        && track.percentage.is_none())
            });
        let append_unused_column_space =
            |slots: &mut Vec<LayoutId>, window: &mut Window, cx: &mut App| {
                if !has_unused_column_space {
                    return;
                }
                // Taffy subtracts the gap again for partial flex growth unless the shares sum to one.
                let mut style = Style {
                    flex_basis: Pixels::ZERO.into(),
                    flex_grow: 1.0 - fraction,
                    flex_shrink: 0.0,
                    ..Style::default()
                };
                let margin = if rtl {
                    &mut style.margin.right
                } else {
                    &mut style.margin.left
                };
                *margin = (-self.gaps.width).into();
                slots.push(window.request_layout(style, [], cx));
            };
        for (index, (cell, &layout)) in self.cells.iter().zip(child_layouts).enumerate() {
            let at = &cell.placement;
            let alignment = self.cell_alignment(at, layout, &sized_tracks, rtl, window, cx);
            let free = at
                .columns
                .clone()
                .all(|col| !occupied.contains(&(at.rows.start, col)));
            let relative_span = at.columns.len() > 1
                && matches!(row_tracks.get(at.rows.start), Some(GridTrack::Fixed(_)))
                && column_tracks[at.columns.clone()]
                    .iter()
                    .any(|track| track.percentage.is_some());
            if at.rows.len() == 1 && free && !relative_span {
                occupied.extend(at.columns.clone().map(|col| (at.rows.start, col)));
                cells_by_row[at.rows.start].push((at.columns.clone(), layout, index, alignment));
            } else {
                let slot = spanning_slot(layout, alignment, window, cx);
                spanning[index] = Some(slot);
                if let Some(item) = aligned.get_mut(index) {
                    *item = Some((slot, layout));
                }
            }
        }

        let auto_growth = if self.definite_height && self.align_rows == AlignContent::Stretch {
            let flexible: f32 = row_tracks
                .iter()
                .filter_map(|track| track.fraction())
                .filter(|share| share.is_finite() && *share > 0.0)
                .sum();
            let count = row_tracks.iter().filter(|track| track.stretches()).count()
                + count.saturating_sub(row_tracks.len());
            (1.0 - flexible).max(0.0) / count.max(1) as f32
        } else {
            0.0
        };
        let mut rows = Vec::with_capacity(count);
        for (index, mut cells) in cells_by_row.into_iter().enumerate() {
            let track = row_tracks.get(index).copied().unwrap_or(GridTrack::Auto);
            let fixed_row_height = matches!(track, GridTrack::Fixed(_));
            cells.sort_by_key(|(columns, _, _, _)| columns.start);
            let mut slots = Vec::new();
            let mut column = 0;
            for (columns, cell, cell_index, alignment) in cells {
                while column < columns.start {
                    slots.push(column_slot(
                        &column_tracks[column..=column],
                        self.gaps.width,
                        None,
                        fixed_row_height,
                        None,
                        window,
                        cx,
                    ));
                    column += 1;
                }
                let tracks = &column_tracks[columns.clone()];
                let relative_slot = if fixed_row_height {
                    None
                } else {
                    relative_column_slot(tracks, self.gaps.width, cell, alignment, window, cx)
                };
                let (slot, bounds) = relative_slot.unwrap_or_else(|| {
                    let slot = column_slot(
                        tracks,
                        self.gaps.width,
                        Some(cell),
                        fixed_row_height,
                        alignment,
                        window,
                        cx,
                    );
                    (slot, slot)
                });
                slots.push(slot);
                if let Some(item) = aligned.get_mut(cell_index) {
                    *item = Some((bounds, cell));
                }
                column = columns.end;
            }
            for track in &column_tracks[column..] {
                slots.push(column_slot(
                    std::slice::from_ref(track),
                    self.gaps.width,
                    None,
                    fixed_row_height,
                    None,
                    window,
                    cx,
                ));
            }
            append_unused_column_space(&mut slots, window, cx);
            let style = row_style(
                track,
                self.gaps.width,
                self.definite_height,
                auto_growth,
                rtl,
            );
            rows.push(window.request_layout(style, slots, cx));
        }
        // A sizing-only row exposes column bounds even when the actual rows contain spans.
        let columns = if spanning.iter().any(Option::is_some) {
            column_tracks
                .iter()
                .map(|track| {
                    column_slot(
                        std::slice::from_ref(track),
                        self.gaps.width,
                        None,
                        true,
                        None,
                        window,
                        cx,
                    )
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let mut root_children = rows.clone();
        if !columns.is_empty() {
            let mut ruler = row_style(
                GridTrack::Fixed(Pixels::ZERO),
                self.gaps.width,
                false,
                0.0,
                rtl,
            );
            ruler.position = Position::Absolute;
            ruler.inset.left = Pixels::ZERO.into();
            ruler.inset.right = Pixels::ZERO.into();
            ruler.inset.top = Pixels::ZERO.into();
            let mut slots = columns.clone();
            append_unused_column_space(&mut slots, window, cx);
            root_children.push(window.request_layout(ruler, slots, cx));
        }
        let mut style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            justify_content: Some(self.align_rows),
            ..Style::default()
        };
        style.size.width = relative(1.0).into();
        if self.definite_height {
            style.size.height = relative(1.0).into();
            style.min_size.height = Pixels::ZERO.into();
        } else if let Some(height) = sized_tracks.intrinsic_height {
            style.size.height = height.into();
        }
        style.gap.height = self.gaps.height.into();
        (
            window.request_layout(style, root_children, cx),
            TrackLayout {
                columns,
                rows,
                spanning,
                aligned,
                rtl,
                deferred_cells: Vec::new(),
            },
        )
    }

    fn prepaint_cells(&mut self, layout: &TrackLayout, window: &mut Window, cx: &mut App) {
        for (index, (cell, span)) in self.cells.iter_mut().zip(&layout.spanning).enumerate() {
            let origin = if let Some(span) = span {
                let at = &cell.placement;
                let start = window.layout_bounds(layout.columns[at.columns.start]);
                let end = window.layout_bounds(layout.columns[at.columns.end - 1]);
                let left = start.left().min(end.left());
                let right = start.right().max(end.right());
                let top = window.layout_bounds(layout.rows[at.rows.start]).top();
                let bottom = window.layout_bounds(layout.rows[at.rows.end - 1]).bottom();
                window.compute_layout(*span, size(right - left, bottom - top).into(), cx);
                Some(point(left, top))
            } else {
                None
            };
            let offset = layout.aligned.get(index).copied().flatten().map_or_else(
                Point::default,
                |(slot, child)| {
                    self.items.overflow_offset(
                        window.layout_bounds(slot),
                        window.layout_bounds(child),
                        layout.rtl,
                    )
                },
            );
            if let Some(origin) = origin {
                cell.child.prepaint_at(origin + offset, window, cx);
            } else {
                window.with_element_offset(offset, |window| cell.child.prepaint(window, cx));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::px;

    #[test]
    fn unresolved_definite_height_defers_percentage_auto_rows_and_partial_alignment() {
        let mut grid = TrackGrid::new(
            vec![GridTrack::Fraction(1.0)],
            vec![GridTrack::minmax(
                GridTrackBreadth::Percent(25.0),
                GridTrackBreadth::Auto,
            )],
            0,
            [],
            size(px(0.0), px(8.0)),
            true,
            size(None, None),
            AutomaticTracks {
                columns: GridTrack::Auto,
                rows: None,
                flow: GridAutoFlow::Row,
            },
        );
        assert!(grid.needs_parent_height());
        grid.content_size.height = Some(px(180.0));
        assert!(!grid.needs_parent_height());

        grid.content_size.height = None;
        grid.rows = vec![GridTrack::Fraction(0.25), GridTrack::Fraction(0.25)];
        assert!(!grid.needs_parent_height());
        grid.align_rows = AlignContent::SpaceBetween;
        assert!(grid.needs_parent_height());
        grid.definite_height = false;
        assert!(!grid.needs_parent_height());
    }

    #[test]
    fn parent_sized_fractional_tracks_keep_their_percentage_minimum() {
        let track = GridTrack::minmax(GridTrackBreadth::Percent(40.0), GridTrackMax::Fraction(1.0));
        let columns = track_sizes(&[track], None, Pixels::ZERO, &[]);
        assert_eq!(columns[0].percentage, Some(TrackPercentage::Minimum(0.4)));
        assert_eq!(columns[0].fraction, 1.0);

        let row = row_style(track, Pixels::ZERO, true, 0.0, false);
        assert_eq!(row.min_size.height, relative(0.4).into());
        assert_eq!(row.flex_basis, Pixels::ZERO.into());
        assert_eq!(row.flex_grow, 1.0);
    }

    #[test]
    fn overflowing_items_keep_their_logical_alignment() {
        let slot = Bounds::new(point(px(24.0), px(20.0)), size(px(100.0), px(56.0)));
        let child = Bounds::new(slot.origin, size(px(140.0), px(76.0)));
        let centered = GridItemPlacement {
            inline: GridItemAlignment::Center,
            block: GridItemAlignment::Center,
        };
        assert_eq!(
            centered.overflow_offset(slot, child, false),
            point(px(-20.0), px(-10.0))
        );
        let logical_edges = GridItemPlacement {
            inline: GridItemAlignment::Start,
            block: GridItemAlignment::End,
        };
        assert_eq!(
            logical_edges.overflow_offset(slot, child, true),
            point(px(-40.0), px(-20.0))
        );
    }

    #[test]
    fn named_areas_reserve_all_cells_before_auto_placement() {
        let named = CellPlacement {
            rows: 0..2,
            columns: 1..2,
        };
        let placements = placements_with_auto(
            vec![
                CellRequest::default(),
                CellRequest::Fixed(named),
                CellRequest::default(),
                CellRequest::default(),
            ],
            2,
            GridAutoFlow::Row,
        );
        assert_eq!(placements[0].rows, 0..1);
        assert_eq!(placements[2].rows, 1..2);
        assert_eq!(placements[2].columns, 0..1);
        assert_eq!(placements[3].rows, 2..3);
    }

    #[test]
    fn column_flow_fills_rows_and_skips_the_whole_named_area() {
        let named = CellPlacement {
            rows: 0..2,
            columns: 1..2,
        };
        let placements = placements_with_auto(
            vec![
                CellRequest::default(),
                CellRequest::default(),
                CellRequest::Fixed(named),
                CellRequest::default(),
                CellRequest::default(),
                CellRequest::default(),
            ],
            2,
            GridAutoFlow::Column,
        );
        let positions: Vec<_> = placements
            .iter()
            .map(|placement| (placement.rows.start, placement.columns.start))
            .collect();
        assert_eq!(positions, [(0, 0), (1, 0), (0, 1), (0, 2), (1, 2), (0, 3)]);
    }

    #[test]
    fn dense_flow_fills_holes_left_by_earlier_spanning_cells() {
        for (flow, dense) in [
            (GridAutoFlow::Row, GridAutoFlow::RowDense),
            (GridAutoFlow::Column, GridAutoFlow::ColumnDense),
        ] {
            let wide = if flow.is_column() {
                CellRequest::Auto {
                    rows: 2,
                    columns: 1,
                }
            } else {
                CellRequest::Auto {
                    rows: 1,
                    columns: 2,
                }
            };
            let children = vec![wide.clone(), wide, CellRequest::default()];
            let sparse = placements_with_auto(children.clone(), 3, flow);
            let dense = placements_with_auto(children, 3, dense);
            if flow.is_column() {
                assert_eq!((sparse[2].rows.start, sparse[2].columns.start), (2, 1));
                assert_eq!((dense[2].rows.start, dense[2].columns.start), (2, 0));
            } else {
                assert_eq!((sparse[2].rows.start, sparse[2].columns.start), (1, 2));
                assert_eq!((dense[2].rows.start, dense[2].columns.start), (0, 2));
            }
        }
    }
}
