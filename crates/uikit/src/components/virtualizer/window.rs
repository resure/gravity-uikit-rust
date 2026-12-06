use std::collections::HashMap;

use gpui::{Pixels, SharedString, px};

use super::{VirtualizerAlignment, VirtualizerRow};

#[derive(Clone, Copy)]
pub(super) struct Measurement {
    pub estimate: Pixels,
    pub actual: Pixels,
}

pub(super) struct Entry<'a> {
    pub row: &'a VirtualizerRow,
    pub parent: Option<&'a SharedString>,
    pub index: usize,
    pub depth: usize,
    pub start: Pixels,
    pub height: Pixels,
    subtree_end: usize,
}

pub(super) struct VirtualWindow<'a> {
    pub entries: Vec<Entry<'a>>,
    pub total: Pixels,
    roots: Vec<usize>,
}

impl<'a> VirtualWindow<'a> {
    fn with_root_capacity(count: usize) -> Self {
        Self {
            entries: Vec::with_capacity(count),
            total: Pixels::ZERO,
            roots: Vec::with_capacity(count),
        }
    }

    pub fn new(rows: &'a [VirtualizerRow], measurements: &[Option<Measurement>]) -> Self {
        let mut model = Self::with_root_capacity(rows.len());
        let (estimated, measured) = rows
            .iter()
            .zip(measurements)
            .filter_map(|(row, sample)| {
                let measured = measurement(row, *sample)?;
                let descendants = descendant_height(row);
                Some((
                    measured.estimate + descendants,
                    measured.actual + descendants,
                ))
            })
            .fold(
                (Pixels::ZERO, Pixels::ZERO),
                |(estimated, measured), (estimate, actual)| {
                    (estimated + estimate, measured + actual)
                },
            );
        let ratio = (estimated > Pixels::ZERO)
            .then(|| measured / estimated)
            .filter(|ratio| ratio.is_finite() && *ratio > 0.0);
        for (index, row) in rows.iter().enumerate() {
            model.roots.push(model.entries.len());
            let height = measurement(row, measurements.get(index).copied().flatten()).map_or_else(
                || {
                    ratio.map_or(row.estimate, |ratio| {
                        let descendants = descendant_height(row);
                        let corrected = px(f32::from((row.estimate + descendants) * ratio).round());
                        valid_height(corrected - descendants)
                    })
                },
                |sample| sample.actual,
            );
            model.push(row, None, index, 0, height, &mut |child| child.estimate);
        }
        model
    }

    pub fn in_flow(
        rows: &'a [VirtualizerRow],
        heights: &HashMap<SharedString, Pixels>,
    ) -> (Self, bool) {
        let mut model = Self::with_root_capacity(rows.len());
        let mut complete = true;
        let mut height_for = |row: &VirtualizerRow| {
            heights.get(&row.key).copied().unwrap_or_else(|| {
                complete = false;
                row.estimate
            })
        };
        for (index, row) in rows.iter().enumerate() {
            model.roots.push(model.entries.len());
            let height = height_for(row);
            model.push(row, None, index, 0, height, &mut height_for);
        }
        (model, complete)
    }

    fn push(
        &mut self,
        row: &'a VirtualizerRow,
        parent: Option<&'a SharedString>,
        index: usize,
        depth: usize,
        height: Pixels,
        child_height: &mut impl FnMut(&VirtualizerRow) -> Pixels,
    ) {
        let position = self.entries.len();
        self.entries.push(Entry {
            row,
            parent,
            index,
            depth,
            start: self.total,
            height,
            subtree_end: position + 1,
        });
        self.total += height;
        for (index, child) in row.children.iter().enumerate() {
            let height = child_height(child);
            self.push(
                child,
                Some(&row.key),
                index,
                depth + 1,
                height,
                child_height,
            );
        }
        if !row.children.is_empty() {
            self.entries[position].subtree_end = self.entries.len();
        }
    }

    pub fn visible_indices(&self, top: Pixels, height: Pixels, overscan: usize) -> Vec<usize> {
        if self.roots.is_empty() || height <= Pixels::ZERO {
            return Vec::new();
        }
        let bottom = top + height;
        let first = self
            .roots
            .partition_point(|&root| self.branch_bottom(root) <= top)
            .min(self.roots.len() - 1);
        let end = self
            .roots
            .partition_point(|&root| self.entries[root].start < bottom)
            .max(first + 1);
        let start = first.saturating_sub(overscan);
        let end = end.saturating_add(overscan).min(self.roots.len());
        let mut visible = Vec::with_capacity(end - start);
        for &root in &self.roots[start..end] {
            self.visible_branch(root, top, bottom, &mut visible);
        }
        visible
    }

    fn visible_branch(&self, index: usize, top: Pixels, bottom: Pixels, visible: &mut Vec<usize>) {
        visible.push(index);
        let end = self.entries[index].subtree_end;
        let mut child = index + 1;
        if child == end {
            return;
        }
        while self.entries[child].subtree_end < end && self.branch_bottom(child) <= top {
            child = self.entries[child].subtree_end;
        }
        loop {
            self.visible_branch(child, top, bottom, visible);
            child = self.entries[child].subtree_end;
            if child == end || self.entries[child].start >= bottom {
                break;
            }
        }
    }

    fn branch_bottom(&self, index: usize) -> Pixels {
        self.entries
            .get(self.entries[index].subtree_end)
            .map_or(self.total, |next| next.start)
    }

    pub fn offset_for_index(
        &self,
        index: usize,
        top: Pixels,
        height: Pixels,
        align: VirtualizerAlignment,
    ) -> Pixels {
        let Some(last) = self.roots.len().checked_sub(1) else {
            return Pixels::ZERO;
        };
        let root = index.min(last);
        let entry = &self.entries[self.roots[root]];
        let end = self.branch_bottom(self.roots[root]);
        aligned_offset(entry.start, end, top, height, align)
    }

    pub fn root_key(&self, index: usize) -> Option<(usize, &SharedString)> {
        let index = index.min(self.roots.len().checked_sub(1)?);
        Some((index, &self.entries[self.roots[index]].row.key))
    }

    pub fn persisted(&self, path: &[usize], selected: &mut Vec<usize>) {
        let Some((root, rest)) = path.split_first() else {
            return;
        };
        let Some(&index) = self.roots.get(*root) else {
            return;
        };
        selected.push(index);
        let mut parent = index;
        for &child in rest {
            let depth = self.entries[parent].depth + 1;
            let Some(index) = (parent + 1..self.entries.len())
                .take_while(|&index| self.entries[index].depth >= depth)
                .find(|&index| {
                    let entry = &self.entries[index];
                    entry.depth == depth && entry.index == child
                })
            else {
                return;
            };
            selected.push(index);
            parent = index;
        }
    }
}

fn descendant_height(row: &VirtualizerRow) -> Pixels {
    row.children.iter().fold(Pixels::ZERO, |height, child| {
        height + child.estimate + descendant_height(child)
    })
}

fn measurement(row: &VirtualizerRow, sample: Option<Measurement>) -> Option<Measurement> {
    sample.filter(|sample| sample.estimate == row.estimate)
}

pub(super) fn valid_height(height: Pixels) -> Pixels {
    if f32::from(height).is_finite() {
        height.max(Pixels::ZERO)
    } else {
        Pixels::ZERO
    }
}

pub(super) fn aligned_offset(
    start: Pixels,
    end: Pixels,
    top: Pixels,
    height: Pixels,
    align: VirtualizerAlignment,
) -> Pixels {
    match align {
        VirtualizerAlignment::Start => start,
        VirtualizerAlignment::Center => start + (end - start - height) * 0.5,
        VirtualizerAlignment::End => end - height,
        VirtualizerAlignment::Auto => nearest_scroll_offset(start, end, top, height),
    }
}

pub(in crate::components) fn nearest_scroll_offset(
    start: Pixels,
    end: Pixels,
    top: Pixels,
    height: Pixels,
) -> Pixels {
    let above = start < top - px(1.0);
    let below = end > top + height + px(1.0);
    if above == below {
        return top;
    }
    let offset = if above == (end - start <= height) {
        start
    } else {
        end - height
    };
    if (offset - top).abs() <= px(1.0) {
        top
    } else {
        offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_rows_keep_local_indexes_and_persist_their_ancestors() {
        let rows = [
            VirtualizerRow::new("group", px(16.0)).children([
                VirtualizerRow::new("first", px(20.0)),
                VirtualizerRow::new("second", px(24.0)),
            ]),
            VirtualizerRow::new("next", px(18.0)),
        ];
        let model = VirtualWindow::new(&rows, &[]);
        assert_eq!(model.total, px(78.0));
        assert_eq!(model.visible_indices(px(16.0), px(20.0), 0), [0, 1]);
        assert_eq!(
            model.entries[2].parent.map(|key| key.as_ref()),
            Some("group")
        );
        let mut pinned = Vec::new();
        model.persisted(&[0, 1], &mut pinned);
        assert_eq!(pinned, [0, 2]);
        assert_eq!(
            model.offset_for_index(9, Pixels::ZERO, px(25.0), VirtualizerAlignment::End),
            px(53.0)
        );
    }

    #[test]
    fn overscan_extends_top_level_rows_and_keeps_nested_ancestry() {
        let rows = [
            VirtualizerRow::new("before", px(20.0)).children([
                VirtualizerRow::new("before-first", px(20.0)),
                VirtualizerRow::new("before-last", px(20.0)),
            ]),
            VirtualizerRow::new("group", px(20.0)).children([
                VirtualizerRow::new("section", px(20.0)).children([
                    VirtualizerRow::new("first", px(20.0)),
                    VirtualizerRow::new("last", px(20.0)),
                ]),
                VirtualizerRow::new("following", px(20.0)),
            ]),
            VirtualizerRow::new("after", px(20.0)).children([
                VirtualizerRow::new("after-first", px(20.0)),
                VirtualizerRow::new("after-last", px(20.0)),
            ]),
        ];
        let model = VirtualWindow::new(&rows, &[]);
        assert_eq!(model.visible_indices(px(120.0), px(20.0), 0), [3, 4, 6]);
        assert_eq!(
            model.visible_indices(px(120.0), px(20.0), 1),
            [0, 2, 3, 4, 6, 8, 9]
        );
    }

    #[test]
    fn flow_uses_actual_nested_heights_for_end_alignment() {
        let rows = [
            VirtualizerRow::new("group", px(10.0))
                .children([VirtualizerRow::new("child", px(10.0))]),
            VirtualizerRow::new("last", px(10.0)),
        ];
        let mut measurements =
            HashMap::from([("group".into(), px(24.0)), ("last".into(), px(40.0))]);
        let (_, complete) = VirtualWindow::in_flow(&rows, &measurements);
        assert!(!complete);
        measurements.insert("child".into(), px(80.0));
        let (model, complete) = VirtualWindow::in_flow(&rows, &measurements);
        assert!(complete);
        assert_eq!(model.entries[2].start, px(104.0));
        assert_eq!(model.total, px(144.0));
        assert_eq!(
            model.offset_for_index(1, px(0.0), px(60.0), VirtualizerAlignment::End),
            px(84.0)
        );
    }

    #[test]
    fn nearest_edge_reveals_the_leading_edge_of_an_oversized_row() {
        let align = VirtualizerAlignment::Auto;
        assert_eq!(
            aligned_offset(px(50.0), px(200.0), px(0.0), px(80.0), align),
            px(50.0)
        );
        assert_eq!(
            aligned_offset(px(50.0), px(200.0), px(250.0), px(80.0), align),
            px(120.0)
        );
        assert_eq!(
            aligned_offset(px(50.0), px(200.0), px(75.0), px(80.0), align),
            px(75.0)
        );
    }

    #[test]
    fn scales_unmeasured_estimates_and_keeps_known_heights() {
        let rows = [
            VirtualizerRow::new("first", px(20.0)),
            VirtualizerRow::new("second", px(30.0)),
            VirtualizerRow::new("last", px(10.0)),
        ];
        let model = VirtualWindow::new(
            &rows,
            &[
                Some(Measurement {
                    estimate: px(20.0),
                    actual: px(40.0),
                }),
                Some(Measurement {
                    estimate: px(30.0),
                    actual: px(50.0),
                }),
            ],
        );
        assert_eq!(model.total, px(108.0));
        assert_eq!(model.entries[0].height, px(40.0));
        assert_eq!(model.entries[1].height, px(50.0));
        assert_eq!(model.entries[2].height, px(18.0));
    }

    #[test]
    fn root_correction_uses_group_height_without_changing_child_estimates() {
        let rows = [
            VirtualizerRow::new("sample", px(20.0))
                .children([VirtualizerRow::new("first child", px(80.0))]),
            VirtualizerRow::new("unmeasured", px(20.0))
                .children([VirtualizerRow::new("second child", px(100.0))]),
            VirtualizerRow::new("last", px(10.0)),
        ];
        let model = VirtualWindow::new(
            &rows,
            &[Some(Measurement {
                estimate: px(20.0),
                actual: px(40.0),
            })],
        );
        assert_eq!(model.entries[2].height, px(44.0));
        assert_eq!(model.entries[3].height, px(100.0));
        assert_eq!(model.entries[4].start, px(264.0));
        assert_eq!(model.total, px(276.0));
    }
}
