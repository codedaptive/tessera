//! `FileReads`: file records and file-level lookups.

use ::shared::{FileRecord, Node};

use crate::database::base::store_error::StoreError;
use crate::database::explore::DominantFileResult;

/// The file reads readers make today: resolve-base's `StoreContext` (crates/resolve-base/src/store_context),
/// resolve's synthesis, graph's `StoreGraphReader` and COBOL copybook lookup (crates/graph/src/graph), repo-state's
/// change count (crates/repo-state/src/engine/count_change_core.rs), tool-explore, tool-grep, tool-nav and
/// tool-node. On a single layer each method answers as the `Store` method of the same name.
pub trait FileReads {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError>;
    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError>;
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError>;
    fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, StoreError>;
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError>;
}
