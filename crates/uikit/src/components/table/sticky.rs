use std::ops::Range;

use gpui::{
    AlignItems, AnyElement, App, Bounds, ContentMask, Display, Element, ElementId, FlexDirection,
    GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, IntoElement, LayoutId,
    MouseMoveEvent, Pixels, ScrollHandle, Style, Window, fill, point, relative,
};

use super::TableColumnSticky;

pub(super) struct StickyColors {
    pub row: Option<Hsla>,
    pub pinned: Hsla,
    pub hover: Option<Hsla>,
}

pub(super) struct StickyCells {
    pub cells: Vec<(Option<TableColumnSticky>, AnyElement)>,
    pub scroll: ScrollHandle,
    pub rtl: bool,
    pub colors: StickyColors,
}

pub(super) struct StickyFrame {
    row_hitbox: Option<Hitbox>,
    scrolling_cells: Vec<(usize, Bounds<Pixels>)>,
    pinned_hitboxes: Vec<(usize, Hitbox)>,
}

impl IntoElement for StickyCells {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for StickyCells {
    type RequestLayoutState = Vec<LayoutId>;
    type PrepaintState = StickyFrame;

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
        let row_hitbox = self
            .colors
            .hover
            .map(|_| window.insert_hitbox(row, HitboxBehavior::Normal));
        let viewport = self.scroll.bounds();
        let pinned: Vec<_> = self
            .cells
            .iter()
            .zip(children.iter())
            .enumerate()
            .filter_map(|(index, ((side, _), &layout))| {
                let offset = sticky_offset((*side)?, self.rtl, row, viewport);
                let mut bounds = window.layout_bounds(layout);
                bounds.origin.x += offset;
                Some((index, offset, bounds))
            })
            .collect();
        let mut scrolling_cells = Vec::new();
        for (index, ((side, child), &layout)) in
            self.cells.iter_mut().zip(children.iter()).enumerate()
        {
            if side.is_none() {
                let bounds = visible_cell(window.layout_bounds(layout), viewport, &pinned);
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    child.prepaint(window, cx)
                });
                scrolling_cells.push((index, bounds));
            }
        }
        let mut pinned_hitboxes = Vec::with_capacity(pinned.len());
        for (position, &(index, offset, bounds)) in pinned.iter().enumerate() {
            let child = &mut self.cells[index].1;
            let bounds = visible_cell(bounds, viewport, &pinned[position + 1..]);
            let hitbox = window.insert_hitbox(bounds, HitboxBehavior::BlockMouseExceptScroll);
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                window.with_element_offset(point(offset, Pixels::ZERO), |window| {
                    child.prepaint(window, cx)
                });
            });
            pinned_hitboxes.push((index, hitbox));
        }
        StickyFrame {
            row_hitbox,
            scrolling_cells,
            pinned_hitboxes,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        row: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        frame: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let hover =
            if let (Some(color), Some(row_hitbox)) = (self.colors.hover, frame.row_hitbox.take()) {
                let pinned: Vec<_> = frame
                    .pinned_hitboxes
                    .iter()
                    .map(|(_, hitbox)| hitbox.id)
                    .collect();
                let hovered = |window: &Window| {
                    row_hitbox.is_hovered(window) || pinned.iter().any(|id| id.is_hovered(window))
                };
                let was_hovered = hovered(window);
                window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, _| {
                    if phase.capture()
                        && was_hovered
                            != (row_hitbox.is_hovered(window)
                                || pinned.iter().any(|id| id.is_hovered(window)))
                    {
                        window.refresh();
                    }
                });
                was_hovered.then_some(color)
            } else {
                None
            };
        if let Some(background) = hover.or(self.colors.row) {
            window.paint_quad(fill(row, background));
        }
        for &(index, bounds) in &frame.scrolling_cells {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                window.paint_layer(bounds, |window| self.cells[index].1.paint(window, cx));
            });
        }
        let color = hover.unwrap_or(self.colors.pinned);
        for (index, hitbox) in &frame.pinned_hitboxes {
            let bounds = hitbox.bounds;
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                window.paint_layer(bounds, |window| {
                    window.paint_quad(fill(bounds, color));
                    self.cells[*index].1.paint(window, cx);
                });
            });
        }
    }
}

fn visible_cell(
    mut cell: Bounds<Pixels>,
    viewport: Bounds<Pixels>,
    above: &[(usize, Pixels, Bounds<Pixels>)],
) -> Bounds<Pixels> {
    if viewport.size.width <= Pixels::ZERO {
        return cell;
    }
    let left = cell.left().clamp(viewport.left(), viewport.right());
    let right = cell.right().clamp(viewport.left(), viewport.right());
    let visible = exposed_bounds(
        left..right,
        above
            .iter()
            .map(|(_, _, bounds)| bounds.left()..bounds.right()),
    );
    cell.origin.x = visible.start;
    cell.size.width = visible.end - visible.start;
    cell
}

fn exposed_bounds(
    cell: Range<Pixels>,
    covering: impl Iterator<Item = Range<Pixels>>,
) -> Range<Pixels> {
    let mut covering: Vec<_> = covering
        .filter(|part| part.start < cell.end && part.end > cell.start)
        .collect();
    if covering.is_empty() {
        return cell;
    }
    covering.sort_unstable_by(|left, right| {
        left.start
            .partial_cmp(&right.start)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut start = cell.start;
    let mut first = None;
    for part in covering {
        if start < part.start {
            if first.is_some() {
                return cell;
            }
            first = Some(start..part.start);
        }
        start = start.max(part.end).min(cell.end);
    }
    match (first, start < cell.end) {
        (None, true) => start..cell.end,
        (None, false) => cell.start..cell.start,
        (Some(exposed), false) => exposed,
        (Some(_), true) => cell,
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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{px, size};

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
    fn narrow_viewports_give_the_later_pin_priority_in_both_directions() {
        let rect = |x, width| Bounds::new(point(px(x), px(0.0)), size(px(width), px(40.0)));
        let viewport = rect(20.0, 160.0);
        for (start, end, remaining) in [
            (rect(20.0, 112.0), rect(80.0, 100.0), rect(20.0, 60.0)),
            (rect(68.0, 112.0), rect(20.0, 100.0), rect(120.0, 60.0)),
        ] {
            let pins = [(0, Pixels::ZERO, start), (1, Pixels::ZERO, end)];
            assert_eq!(visible_cell(start, viewport, &pins[1..]), remaining);
            assert_eq!(visible_cell(end, viewport, &[]), end);
            assert_eq!(
                visible_cell(rect(-80.0, 400.0), viewport, &pins).size.width,
                Pixels::ZERO
            );
        }
    }

    #[test]
    fn interior_overlap_preserves_both_exposed_sides() {
        let cell = px(0.0)..px(120.0);
        assert_eq!(
            exposed_bounds(cell.clone(), [px(24.0)..px(96.0)].into_iter()),
            cell
        );
        assert_eq!(
            exposed_bounds(cell, [px(50.0)..px(140.0)].into_iter()),
            px(0.0)..px(50.0)
        );
    }
}
