//! `upsert_metadata`: on the caller's rows, set one project metadata value.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use crate::database::base::store_error::StoreError;

/// Set `key` to `value`, stamped `updated_at`, on `rows`, replacing any earlier value. It writes no revision and
/// checks no writer; callers do.
pub(in crate::database) fn upsert_metadata(
    rows: &dyn RowStore,
    key: &str,
    value: &str,
    updated_at: i64,
) -> Result<(), StoreError> {
    let values = BTreeMap::from([
        ("key".to_string(), TypedValue::Text(key.to_string())),
        ("value".to_string(), TypedValue::Text(value.to_string())),
        ("updated_at".to_string(), TypedValue::Int(updated_at)),
    ]);
    rows.upsert("project_metadata", values, &["key".to_string()])
        .map(|_| ())
        .map_err(StoreError::Kit)
}
