//! `write_search_meta`: replace the sidecar's `search_meta` row.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use super::search_meta::SearchMeta;

/// Write `meta` as the one `search_meta` row (`id` 1), replacing the one there.
pub(super) fn write_search_meta(rows: &dyn RowStore, meta: &SearchMeta) -> Result<(), String> {
    let values = BTreeMap::from([
        ("id".to_string(), TypedValue::Int(1)),
        ("documents".to_string(), TypedValue::Int(meta.documents)),
        (
            "total_tokens".to_string(),
            TypedValue::Int(meta.total_tokens),
        ),
        (
            "base_generation".to_string(),
            TypedValue::Int(meta.base_generation),
        ),
        (
            "delta_generation".to_string(),
            TypedValue::Int(meta.delta_generation),
        ),
        ("delta_pads".to_string(), TypedValue::Int(meta.delta_pads)),
    ]);
    rows.upsert("search_meta", values, &["id".to_string()])
        .map(|_| ())
        .map_err(|err| format!("search sidecar: writing search_meta: {err}"))
}
