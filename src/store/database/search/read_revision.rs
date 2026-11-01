//! `read_revision`: the revision counter as stored.

use persistence_kit::{RowStore, TypedValue};

use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::text_eq::text_eq;
use crate::store::database::search::revision_key::REVISION_KEY;
use crate::store::row::RowError;

/// The counter under `REVISION_KEY` on `rows`, or `None` when no write transaction has committed yet. One read of
/// the metadata table's primary key. A value that is not a decimal `u64` is `RowError::UnknownValue`: the store
/// wrote it, so text it cannot read is corruption, not a value to start over from.
pub(in crate::store::database) fn read_revision(
    rows: &dyn RowStore,
) -> Result<Option<u64>, StoreError> {
    let predicate = text_eq("project_metadata", "key", REVISION_KEY);
    let found = rows
        .query_projected(
            "project_metadata",
            &["value"],
            Some(&predicate),
            &[],
            Some(1),
            None,
        )
        .map_err(StoreError::Kit)?;
    let Some(row) = found.into_iter().next() else {
        return Ok(None);
    };
    let unreadable = |value: String| {
        StoreError::Row(RowError::UnknownValue {
            column: "value",
            value,
        })
    };
    match row.get("value") {
        Some(TypedValue::Text(text)) => {
            text.parse().map(Some).map_err(|_| unreadable(text.clone()))
        }
        other => Err(unreadable(format!("{other:?}"))),
    }
}
