//! `Store::metadata`: read one project metadata value.

use persistence_kit::TypedValue;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SyncReads;
use crate::database::query::text_eq::text_eq;

impl Store {
    /// The value of `key`, or `None` when it was never set (the fork's `getMetadata`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`SyncReads for
    /// LayeredStore`).
    pub fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return SyncReads::metadata(layer, key);
        }
        let predicate = text_eq("project_metadata", "key", key);
        let found = self
            .rows()
            .query_projected(
                "project_metadata",
                &["value"],
                Some(&predicate),
                &[],
                Some(1),
                None,
            )
            .map_err(StoreError::Kit)?;
        Ok(found.into_iter().find_map(|row| match row.get("value") {
            Some(TypedValue::Text(value)) => Some(value.clone()),
            _ => None,
        }))
    }
}
