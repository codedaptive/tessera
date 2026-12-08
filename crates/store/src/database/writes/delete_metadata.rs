//! `delete_metadata`: on the caller's rows, delete one project metadata value.

use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;

/// Delete the `project_metadata` row for `key` on `rows`; nothing changes when there is none. It opens no
/// transaction, writes no revision and checks no writer; callers do.
pub(in crate::database) fn delete_metadata(rows: &dyn RowStore, key: &str) -> Result<(), StoreError> {
    rows.delete("project_metadata", &text_eq("project_metadata", "key", key))
        .map(|_| ())
        .map_err(StoreError::Kit)
}
