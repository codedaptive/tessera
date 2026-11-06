//! `Store::set_metadata`: set one project metadata value.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;

impl Store {
    /// Set `key` to `value`, stamped `updated_at` (milliseconds since the epoch, the caller's clock), replacing any
    /// earlier value (the fork's `setMetadata`).
    pub fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError> {
        self.require_writer()?;
        let values = BTreeMap::from([
            ("key".to_string(), TypedValue::Text(key.to_string())),
            ("value".to_string(), TypedValue::Text(value.to_string())),
            ("updated_at".to_string(), TypedValue::Int(updated_at)),
        ]);
        self.rows()
            .upsert("project_metadata", values, &["key".to_string()])
            .map(|_| ())
            .map_err(StoreError::Kit)
    }
}
