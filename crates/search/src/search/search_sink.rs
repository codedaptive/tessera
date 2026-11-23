//! `SearchSink`: where the builder tells the search sidecar what the store now holds.

use std::path::Path;

use ::shared::Node;

/// The search sidecar as the builder sees it (design note `search-core-design.md`, "Writer = the builder"). The
/// tools lane's `SearchWriter` implements it and is the builder's sink; `NoSearchSink` is the sink of a build with no
/// sidecar, and `RecordingSearchSink` lets tests see the calls. The store is the truth: every call is made after the
/// store's own commit, and a failed call never fails the build or the sync that made it (it becomes a warning in the
/// result, and the builder discards the sidecar so the next writer it opens rebuilds it).
///
/// The sidecar keeps the store's revision (`Store::revision`) it last caught up with: `stamp` writes it inside each
/// batch, and `stamped` reads it back for the startup check (`check_search`: a stamp that differs from the store's
/// revision means the sidecar missed a write, and it is rebuilt). Both have defaults for a sidecar that keeps no
/// stamp: `stamp` does nothing and `stamped` answers `None`.
pub trait SearchSink {
    /// Replace everything with `nodes`, every node the store holds: after a full index.
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String>;
    /// `rebuild`, calling `progress` from inside the work so a caller that must show liveness during a long rebuild
    /// (a watchdog on a cold index) can. The default ignores `progress` and calls `rebuild`.
    fn rebuild_with_progress(
        &mut self,
        nodes: &[Node],
        _progress: &mut dyn FnMut(),
    ) -> Result<(), String> {
        self.rebuild(nodes)
    }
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
    /// Inside a batch: the sidecar now holds what the store held at `revision` (`Store::revision`, read after the
    /// store's commits). Kept when the batch commits.
    fn stamp(&mut self, _revision: u64) -> Result<(), String> {
        Ok(())
    }
    /// The revision the last committed `stamp` wrote; `None` when the sidecar keeps no stamp or none was written.
    fn stamped(&mut self) -> Result<Option<u64>, String> {
        Ok(None)
    }
}
