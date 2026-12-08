//! `Store::own_completion`: whether this store's own last job finished.

use persistence_kit::{Column, StoragePredicate, StorageRow, TypedValue};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::index_completion::IndexCompletion;
use crate::row::RowError;
use crate::schema::{INDEX_INCOMPLETE_KEY, WRITE_COUNT_KEY};

impl Store {
    /// The store's own completion, never the stack's: `Incomplete` when its incomplete mark is set, else `Complete`
    /// when a write count is recorded, else `Unrecorded`; a count that is not a decimal `u64` is
    /// `RowError::UnknownValue`. Both keys are read in one statement, so they come from one state of the file (server
    /// spec rule 54). On an overlay write handle (`LayeredStore::into_store`) it is the top layer's own
    /// (`LayeredStore::own_completion`); `Store::completion` folds the stack there. For every layer's own completion
    /// in one state, `Store::read_one_state` answers a `StateRead` whose `LayerState::completion` is read per layer,
    /// with no pin check.
    pub fn own_completion(&self) -> Result<IndexCompletion, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.own_completion();
        }
        let keys = vec![
            TypedValue::Text(INDEX_INCOMPLETE_KEY.to_string()),
            TypedValue::Text(WRITE_COUNT_KEY.to_string()),
        ];
        let predicate = StoragePredicate::In(Column::new("project_metadata", "key"), keys);
        let rows = self
            .rows()
            .query_projected("project_metadata", &["key", "value"], Some(&predicate), &[], None, None)
            .map_err(StoreError::Kit)?;
        decode(&rows)
    }
}

/// The completion the mark and count rows show: the mark wins, then a readable count.
fn decode(rows: &[StorageRow]) -> Result<IndexCompletion, StoreError> {
    if rows.iter().any(|row| is_key(row, INDEX_INCOMPLETE_KEY)) {
        return Ok(IndexCompletion::Incomplete);
    }
    match rows.iter().find(|row| is_key(row, WRITE_COUNT_KEY)) {
        Some(row) => count_value(row).map(|_| IndexCompletion::Complete),
        None => Ok(IndexCompletion::Unrecorded),
    }
}

fn is_key(row: &StorageRow, key: &str) -> bool {
    matches!(row.get("key"), Some(TypedValue::Text(text)) if text == key)
}

/// The count row's value as a decimal `u64`; any other value is corruption, as `read_counter` treats it.
fn count_value(row: &StorageRow) -> Result<u64, StoreError> {
    let unreadable = |value: String| StoreError::Row(RowError::UnknownValue { column: "value", value });
    match row.get("value") {
        Some(TypedValue::Text(text)) => text.parse().map_err(|_| unreadable(text.clone())),
        other => Err(unreadable(format!("{other:?}"))),
    }
}
