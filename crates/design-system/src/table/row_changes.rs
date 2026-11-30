use std::collections::HashMap;
use std::sync::Arc;

use leptos::prelude::*;

use super::column::Column;
use super::data_table::{RowAttribute, TableRows};

#[cfg(feature = "hydrate")]
const FRESH_MILLISECONDS: f64 = 1000.0;

type CellKeys = HashMap<String, Vec<String>>;

#[derive(Clone, Debug, Default, PartialEq)]
struct RowChanges {
    cells: Option<CellKeys>,
    changed: HashMap<String, Vec<usize>>,
    at_milliseconds: f64,
}

impl RowChanges {
    fn after(previous: Option<&Self>, cells: CellKeys) -> Self {
        let Some(before) = previous
            .and_then(|previous| previous.cells.as_ref())
            .filter(|before| shares_a_row(before, &cells))
        else {
            return Self {
                cells: Some(cells),
                ..Self::default()
            };
        };
        let changed = cells
            .iter()
            .filter_map(|(key, current)| {
                let columns: Vec<usize> = match before.get(key) {
                    None => (0..current.len()).collect(),
                    Some(earlier) => current
                        .iter()
                        .zip(earlier)
                        .enumerate()
                        .filter_map(|(index, (now, then))| (now != then).then_some(index))
                        .collect(),
                };
                (!columns.is_empty()).then(|| (key.clone(), columns))
            })
            .collect();
        Self {
            cells: Some(cells),
            changed,
            at_milliseconds: now_milliseconds(),
        }
    }

    fn fresh_columns(&self, key: &str) -> Vec<usize> {
        if !is_fresh(self.at_milliseconds) {
            return Vec::new();
        }
        self.changed.get(key).cloned().unwrap_or_default()
    }
}

fn shares_a_row(before: &CellKeys, after: &CellKeys) -> bool {
    after.keys().any(|key| before.contains_key(key))
}

#[cfg(feature = "hydrate")]
fn now_milliseconds() -> f64 {
    js_sys::Date::now()
}

#[cfg(not(feature = "hydrate"))]
const fn now_milliseconds() -> f64 {
    0.0
}

#[cfg(feature = "hydrate")]
fn is_fresh(at_milliseconds: f64) -> bool {
    now_milliseconds() - at_milliseconds < FRESH_MILLISECONDS
}

#[cfg(not(feature = "hydrate"))]
const fn is_fresh(_at_milliseconds: f64) -> bool {
    false
}

fn cell_keys<Row: Send + Sync>(
    rows: &[Row],
    key_for_row: &RowAttribute<Row>,
    columns: &[Column<Row>],
) -> CellKeys {
    rows.iter()
        .map(|row| {
            let cells = columns
                .iter()
                .map(|column| (column.value)(row).filter_key())
                .collect();
            (key_for_row(row), cells)
        })
        .collect()
}

pub(super) struct RowChangeTracker<Row: Send + Sync + 'static> {
    key_for_row: RowAttribute<Row>,
    changes: Memo<RowChanges>,
}

impl<Row: Send + Sync + 'static> Clone for RowChangeTracker<Row> {
    fn clone(&self) -> Self {
        Self {
            key_for_row: Arc::clone(&self.key_for_row),
            changes: self.changes,
        }
    }
}

impl<Row: Send + Sync + 'static> RowChangeTracker<Row> {
    pub(super) fn new(
        key_for_row: RowAttribute<Row>,
        columns: Arc<[Column<Row>]>,
        rows: TableRows<Row>,
    ) -> Self {
        let memo_key = Arc::clone(&key_for_row);
        let changes = Memo::new(move |previous: Option<&RowChanges>| {
            rows.with(|loaded| match loaded {
                Some(Ok(rows)) => RowChanges::after(previous, cell_keys(rows, &memo_key, &columns)),
                _ => previous.cloned().unwrap_or_default(),
            })
        });
        Self {
            key_for_row,
            changes,
        }
    }

    pub(super) fn changed_columns(&self, row: &Row) -> Vec<usize> {
        let key = (self.key_for_row)(row);
        self.changes
            .try_with_untracked(|changes| changes.fresh_columns(&key))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(rows: &[(&str, &[&str])]) -> CellKeys {
        rows.iter()
            .map(|(key, cells)| {
                (
                    (*key).to_owned(),
                    cells.iter().map(|cell| (*cell).to_owned()).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn the_first_rows_seen_are_not_changes() {
        let first = RowChanges::after(None, keys(&[("1", &["A", "2"])]));
        assert!(first.changed.is_empty());
    }

    #[test]
    fn only_the_cells_that_differ_are_changed() {
        let first = RowChanges::after(None, keys(&[("1", &["A", "2"]), ("2", &["B", "5"])]));
        let second = RowChanges::after(
            Some(&first),
            keys(&[("1", &["A", "3"]), ("2", &["B", "5"])]),
        );
        assert_eq!(second.changed.get("1"), Some(&vec![1]));
        assert_eq!(second.changed.get("2"), None);
    }

    #[test]
    fn a_page_of_different_rows_is_not_a_change() {
        let first = RowChanges::after(None, keys(&[("1", &["A", "2"]), ("2", &["B", "5"])]));
        let second = RowChanges::after(
            Some(&first),
            keys(&[("3", &["C", "7"]), ("4", &["D", "8"])]),
        );
        assert!(second.changed.is_empty());
    }

    #[test]
    fn a_new_row_changes_every_cell() {
        let first = RowChanges::after(None, keys(&[("1", &["A", "2"])]));
        let second = RowChanges::after(
            Some(&first),
            keys(&[("1", &["A", "2"]), ("9", &["Z", "1"])]),
        );
        assert_eq!(second.changed.get("9"), Some(&vec![0, 1]));
        assert_eq!(second.changed.get("1"), None);
    }
}
