//! `read_search_meta`: the sidecar's `search_meta` row.

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use super::row_int::row_int;
use super::search_meta::SearchMeta;

/// The `search_meta` row, or `None` when the writer has not written one yet (no rebuild and no commit since the
/// sidecar was created).
pub(super) fn read_search_meta(rows: &dyn RowStore) -> Result<Option<SearchMeta>, String> {
    let one = StoragePredicate::Eq(Column::new("search_meta", "id"), TypedValue::Int(1));
    let found = rows
        .query("search_meta", Some(&one), &[], Some(1), None)
        .map_err(|err| format!("search sidecar: reading search_meta: {err}"))?;
    let Some(row) = found.first() else {
        return Ok(None);
    };
    let int = |column| row_int(row, "search_meta", column);
    Ok(Some(SearchMeta {
        documents: int("documents")?,
        total_tokens: int("total_tokens")?,
        base_generation: int("base_generation")?,
        delta_generation: int("delta_generation")?,
        delta_pads: int("delta_pads")?,
    }))
}
