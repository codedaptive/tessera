//! `FileReads`: file records and file-level lookups.

use ::shared::{FileRecord, Node, Severity};

use crate::database::base::store_error::StoreError;
use crate::database::explore::DominantFileResult;

/// The file reads readers make today: resolve-base's `StoreContext` (crates/resolve-base/src/store_context),
/// resolve's synthesis, graph's `StoreGraphReader` and COBOL copybook lookup (crates/graph/src/graph), repo-state's
/// change count (crates/repo-state/src/engine/count_change_core.rs), tool-explore, tool-grep, tool-nav,
/// tool-node, and tool-support's `failed_parse_count` (crates/tool-support/src/completeness/failed_parse_count.rs),
/// which reads `all_files`. On a single layer each method answers as the `Store` method of the same name.
pub trait FileReads {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError>;
    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError>;
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError>;
    fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, StoreError>;
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError>;

    /// The number of files whose `errors` hold an error-severity extraction error; a file with warnings only is not
    /// counted. This is the tool's reading of SPEC rule 46's `not-indexed` reason: a file that failed to parse has a
    /// files row but no symbols. This default decodes `all_files`, so implementors outside store compile unchanged;
    /// `Store` and `LayeredStore` answer with a count instead.
    fn failed_parse_count(&self) -> Result<usize, StoreError> {
        Ok(self
            .all_files()?
            .iter()
            .filter(|file| file.errors.iter().flatten().any(|error| error.severity == Severity::Error))
            .count())
    }
}
