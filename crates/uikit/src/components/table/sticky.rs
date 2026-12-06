use std::ops::Range;

use gpui::{
    AlignItems, AnyElement, App, Bounds, ContentMask, Display, Element, ElementId, FlexDirection,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, ScrollHandle, Style,
    Window, point, relative, size,
};

use super::TableColumnSticky;

pub(super) struct StickyCells {
    pub cells: Vec<(Option<TableColumnSticky>, AnyElement)>,
    pub scroll: ScrollHandle,
    pub rtl: bool,
}

impl IntoElement for StickyCells {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for StickyCells {
    type RequestLayoutState = Vec<LayoutId>;
    type PrepaintState = Vec<(usize, Bounds<Pixels>)>;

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
    ) -> (LayoutId, Self::RequestLayoutState) {
        let children: Vec<_> = self
            .cells
            .iter_mut()
            .map(|(_, child)| child.request_layout(window, cx))
            .collect();
        let mut style = Style {
            display: Display::Flex,
            flex_direction: if self.rtl {
                FlexDirection::RowReverse
            } else {
                FlexDirection::Row
            },
            align_items: Some(AlignItems::Stretch),
            flex_shrink: 0.0,
            ..Style::default()
        };
        style.size.width = relative(1.0).into();
        (
            window.request_layout(style, children.iter().copied(), cx),
            children,
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        row: Bounds<Pixels>,
        children: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let viewport = self.scroll.bounds();
        let order: Vec<_> = [false, true]
            .into_iter()
            .flat_map(|sticky| {
                self.cells
                    .iter()
                    .enumerate()
                    .filter_map(move |(index, (side, _))| {
                        (side.is_some() == sticky).then_some(index)
                    })
            })
            .collect();
        let bounds: Vec<_> = self
            .cells
            .iter()
            .zip(children)
            .map(|((side, _), &mut child)| {
                let mut bounds = window.layout_bounds(child);
                let offset = side.map_or(Pixels::ZERO, |side| {
                    sticky_offset(side, self.rtl, row, viewport)
                });
                bounds.origin.x += offset;
                (bounds, offset)
            })
            .collect();
        let mut paint = Vec::with_capacity(order.len());
        for (position, &index) in order.iter().enumerate() {
            let (cell, offset) = bounds[index];
            let visible = visible_interval(
                cell.left()..cell.right(),
                order[position + 1..].iter().filter_map(|&later| {
                    let covered = bounds[later].0;
                    self.cells[later].0.map(|_| covered.left()..covered.right())
                }),
            );
            let bounds = Bounds::new(
                point(visible.start, cell.top()),
                size(visible.end - visible.start, cell.size.height),
            );
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                window.with_element_offset(point(offset, Pixels::ZERO), |window| {
                    self.cells[index].1.prepaint(window, cx)
                });
            });
            paint.push((index, bounds));
        }
        paint
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        paint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        for &(index, bounds) in paint.iter() {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                self.cells[index].1.paint(window, cx)
            });
        }
    }
}

fn sticky_offset(
    side: TableColumnSticky,
    rtl: bool,
    row: Bounds<Pixels>,
    viewport: Bounds<Pixels>,
) -> Pixels {
    if (side == TableColumnSticky::Start) != rtl {
        (viewport.left() - row.left()).max(Pixels::ZERO)
    } else {
        (viewport.right() - row.right()).min(Pixels::ZERO)
    }
}

fn visible_interval(
    cell: Range<Pixels>,
    covered: impl Iterator<Item = Range<Pixels>>,
) -> Range<Pixels> {
    let mut overlaps: Vec<_> = covered
        .filter(|cover| cover.start < cell.end && cover.end > cell.start)
        .collect();
    if overlaps.is_empty() {
        return cell;
    }
    overlaps.sort_unstable_by(|left, right| {
        left.start
            .partial_cmp(&right.start)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut start = cell.start;
    let mut best = start..start;
    for cover in overlaps {
        if cover.start - start > best.end - best.start {
            best = start..cover.start;
        }
        start = start.max(cover.end).min(cell.end);
    }
    if cell.end - start > best.end - best.start {
        best = start..cell.end;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::px;

    #[test]
    fn pinned_edges_follow_direction_and_scroll_offset() {
        let viewport = Bounds::new(point(px(100.0), px(0.0)), size(px(300.0), px(40.0)));
        let row = Bounds::new(point(px(30.0), px(0.0)), size(px(560.0), px(40.0)));
        assert_eq!(
            sticky_offset(TableColumnSticky::Start, false, row, viewport),
            px(70.0)
        );
        assert_eq!(
            sticky_offset(TableColumnSticky::End, false, row, viewport),
            px(-190.0)
        );
        assert_eq!(
            sticky_offset(TableColumnSticky::Start, true, row, viewport),
            px(-190.0)
        );
        assert_eq!(
            sticky_offset(TableColumnSticky::End, true, row, viewport),
            px(70.0)
        );
    }

    #[test]
    fn pinned_cells_exclude_covered_pointer_targets() {
        assert_eq!(
            visible_interval(
                px(0.0)..px(120.0),
                [px(60.0)..px(110.0), px(0.0)..px(36.0)].into_iter()
            ),
            px(36.0)..px(60.0)
        );
    }
}
