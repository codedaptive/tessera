//! `SearchSink`: where the builder tells the search sidecar what the store now holds.

use std::path::Path;

use crate::shared::Node;

/// The search sidecar as the builder sees it (design note `search-core-design.md`, "Writer = the builder"). The
/// tools lane's `SearchWriter` implements it; `NoSearchSink` stands in until then, and `RecordingSearchSink` lets
/// tests see the calls. The store is the truth: every call is made after the store's own commit, and a failed call
/// never fails the build or the sync that made it (it becomes a warning in the result, and the sidecar is rebuilt
/// at the next startup, when its stamp no longer matches the store's).
pub trait SearchSink {
    /// Replace everything with `nodes`, every node the store holds: after a full index.
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String>;
    /// Start one sync batch.
    fn begin(&mut self) -> Result<(), String>;
    /// The file at `path` (root-relative) now has exactly `nodes`.
    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String>;
    /// The file at `path` is no longer indexed.
    fn remove_file(&mut self, path: &str) -> Result<(), String>;
    /// End the batch `begin` started.
    fn commit(&mut self) -> Result<(), String>;
    /// The index at `db_path` was deleted: delete the sidecar beside it.
    fn discard(&mut self, db_path: &Path) -> Result<(), String>;
}
