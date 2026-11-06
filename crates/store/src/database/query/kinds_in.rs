//! `kinds_in`: an edge-kind filter.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::shared::EdgeKind;

/// `table.kind IN (kinds)`, or `None` for no kinds, which means every kind (the fork's `kinds?: EdgeKind[]`).
pub(in crate::store::database) fn kinds_in(
    table: &str,
    kinds: &[EdgeKind],
) -> Option<StoragePredicate> {
    if kinds.is_empty() {
        return None;
    }
    let values = kinds
        .iter()
        .map(|k| TypedValue::Text(k.as_str().to_string()))
        .collect();
    Some(StoragePredicate::In(Column::new(table, "kind"), values))
}
