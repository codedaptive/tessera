//! What the server asks of the index builder.

use std::path::Path;

/// The server's side of the index builder: the builder does every index write and the server is its only
/// client (docs/SPEC-codegraph-server-2026-10-30.md item 9). An engine that has one asks it to `ensure` before
/// each tool call runs, and its open-project table asks it to `release` each root the table lets go of; whoever
/// made the engine `stop`s it once the engine has shut down. None of the three fails or answers: a builder that
/// cannot help leaves the call to be answered from whatever index exists.
pub trait ProjectBuilder: Send + Sync {
    /// Have the index that answers `project_path` held, or its build queued, for a session anchored at
    /// `anchor_root`. Returns once the builder has answered (or given up).
    fn ensure(&self, project_path: &Path, anchor_root: &Path);

    /// Let go of `root`: the builder stops its watcher and frees its writer slot. Returns once it has.
    fn release(&self, root: &Path);

    /// Stop the builder for good; a later `ensure` or `release` does nothing.
    fn stop(&self);
}
