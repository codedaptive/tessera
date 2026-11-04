//! `StoreError::is_not_a_database`: recognize SQLite's NOTADB failure through the Kit.

use persistence_kit::StorageError;

use crate::store::database::base::store_error::StoreError;

impl StoreError {
    /// True only for the Kit's backend error containing SQLite's NOTADB message.
    /// The Kit flattens SQLite error codes to text and may prefix the message with its operation.
    pub(in crate::store) fn is_not_a_database(&self) -> bool {
        match self {
            StoreError::Kit(StorageError::BackendError { underlying }) => {
                underlying.contains("file is not a database")
            }
            _ => false,
        }
    }
}
