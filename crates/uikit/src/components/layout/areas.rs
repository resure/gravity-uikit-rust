use std::collections::BTreeMap;
use std::ops::Range;

/// A validated template of named rectangles in a grid.
#[derive(Clone, Debug)]
pub struct GridAreas {
    pub(super) rows: u16,
    pub(super) columns: u16,
    pub(super) cells: BTreeMap<String, (Range<i16>, Range<i16>)>,
}

impl GridAreas {
    /// Parse whitespace-separated names, one string per row. A token made of dots is empty.
    /// Returns `None` for empty templates, unequal row lengths, or nonrectangular areas.
    pub fn new(rows: impl IntoIterator<Item = impl AsRef<str>>) -> Option<Self> {
        let mut width = None;
        let mut height = 0;
        let mut bounds = BTreeMap::<String, AreaBounds>::new();
        for (row_index, row) in rows.into_iter().enumerate() {
            height = i16::try_from(row_index + 1).ok()?;
            let bottom = height.checked_add(1)?;
            let mut columns = 0;
            for (column_index, name) in row.as_ref().split_whitespace().enumerate() {
                columns = i16::try_from(column_index + 1).ok()?;
                let right = columns.checked_add(1)?;
                if name.bytes().all(|byte| byte == b'.') {
                    continue;
                }
                if name.contains('.') {
                    return None;
                }
                let area = bounds
                    .entry(name.to_owned())
                    .or_insert_with(|| AreaBounds::new(height, columns));
                area.rows.end = bottom;
                area.columns.start = area.columns.start.min(columns);
                area.columns.end = area.columns.end.max(right);
                area.cells += 1;
            }
            if columns == 0 || width.is_some_and(|width| columns != width) {
                return None;
            }
            width = Some(columns);
        }
        let cells = bounds.into_iter().map(|(name, area)| {
            let rows = area.rows.len();
            let columns = area.columns.len();
            (area.cells == rows * columns).then_some((name, (area.rows, area.columns)))
        });
        Some(Self {
            rows: height as u16,
            columns: width? as u16,
            cells: cells.collect::<Option<_>>()?,
        })
    }
}

struct AreaBounds {
    rows: Range<i16>,
    columns: Range<i16>,
    cells: usize,
}

impl AreaBounds {
    fn new(row: i16, column: i16) -> Self {
        Self {
            rows: row..row + 1,
            columns: column..column + 1,
            cells: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_named_areas_to_grid_line_ranges() {
        let template = GridAreas::new(["header header header", "menu main main", "menu . ..."])
            .expect("valid template");
        assert_eq!((template.rows, template.columns), (3, 3));
        assert_eq!(template.cells["header"], (1..2, 1..4));
        assert_eq!(template.cells["menu"], (2..4, 1..2));
        assert_eq!(template.cells["main"], (2..3, 2..4));
        assert_eq!(template.cells.len(), 3);
    }

    #[test]
    fn rejects_inconsistent_dimensions_and_nonrectangular_names() {
        assert!(GridAreas::new(["a a", "a ."]).is_none());
        assert!(GridAreas::new(["a . a"]).is_none());
        assert!(GridAreas::new(["a b", "a"]).is_none());
        assert!(GridAreas::new(["", ""]).is_none());
    }
}
