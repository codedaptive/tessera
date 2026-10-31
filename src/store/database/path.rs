//! `Store::path`: the database file.

use std::path::Path;

use super::store::Store;

impl Store {
    /// The database file this store has open.
    pub fn path(&self) -> &Path {
        &self.path
    }
}
