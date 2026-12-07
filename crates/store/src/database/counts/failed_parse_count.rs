//! `Store::failed_parse_count`: how many files failed to parse.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;
use crate::database::query::error_severity_errors::error_severity_errors;

impl Store {
    /// The number of files whose `errors` hold an error-severity extraction error; a file with warnings only is
    /// not counted. This is the tool's reading of SPEC rule 46's `not-indexed` reason: a file that failed to parse
    /// has a files row but no symbols. One `COUNT` over
    /// `files` (`error_severity_errors`), with no row decoded. On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn failed_parse_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::failed_parse_count(layer);
        }
        self.rows().count("files", Some(&error_severity_errors())).map_err(StoreError::Kit)
    }
}
