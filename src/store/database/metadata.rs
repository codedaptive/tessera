//! `Store::metadata`: read one project metadata value.

use persistence_kit::TypedValue;

use super::store::Store;
use super::store_error::StoreError;
use super::text_eq::text_eq;

impl Store {
    /// The value of `key`, or `None` when it was never set (the fork's `getMetadata`).
    pub fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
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
