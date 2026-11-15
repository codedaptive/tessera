//! `insert_or_ignore`: insert a row unless its primary key is already stored.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, StorageError, TypedValue};

use crate::database::base::store_error::StoreError;

/// Insert `values` into `table` on `rows` (the caller's transaction); a row whose primary key is already stored is
/// kept and nothing is written. Returns whether a row was inserted. The overlay's `path_tombstones`,
/// `edge_overrides` and `reference_overrides`, and `name_segment_vocab` (`insert_name_segments`), are keyed by their
/// whole row, so writing one twice is a no-op, and the content revision moves only for a real insert
/// (`ChangeCountingRows` notes only a write that succeeded; `name_segment_vocab` is not a content table, so its
/// rows never move it).
pub(in crate::database) fn insert_or_ignore(
    rows: &dyn RowStore,
    table: &str,
    values: BTreeMap<String, TypedValue>,
) -> Result<bool, StoreError> {
    match rows.insert(table, values) {
        Ok(_) => Ok(true),
        Err(StorageError::DuplicateKey { .. }) => Ok(false),
        Err(err) => Err(StoreError::Kit(err)),
    }
}
