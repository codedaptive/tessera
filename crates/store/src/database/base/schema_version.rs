//! `Store::schema_version`: the format version recorded in the file.

use persistence_kit::Storage;

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::schema::STORE_KIT_ID;

impl Store {
    /// The version PersistenceKit recorded for the store's kit id: `STORE_SCHEMA_VERSION` for any store that opened.
    pub fn schema_version(&self) -> Result<i32, StoreError> {
        self.lock_connection()
            .storage
            .current_schema_version_for(STORE_KIT_ID)
            .map_err(StoreError::Kit)
    }
}
