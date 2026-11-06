//! The cheap gate that keeps reads of an open, held index off the builder's request pipe.

use ::server_core::anchor::git_root_by_stat;
use crate::builder::ProjectBuilder;
use crate::engine::Engine;
use ::host_lock::writer::writer_pid_path;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use std::path::Path;

/// Freshness presence proves a builder hold, not watcher health: degraded or recovering holds still count.
/// A database must also have been selected from disk and opened by this engine. A rebuild fence or a git
/// entry below the selected index requires the builder even if that index is already open and held.
pub(super) fn needs_builder_ensure(
    engine: &Engine,
    builder: &dyn ProjectBuilder,
    project_path: &Path,
    selected: Option<&Path>,
) -> bool {
    let Some(root) = selected else {
        return true;
    };
    if !engine.projects.roots().iter().any(|open| open == root) || builder.freshness(root).is_none() {
        return true;
    }
    if writer_pid_path(root, REBUILD_LOCK_FILE).exists() {
        return true;
    }
    git_root_by_stat(project_path)
        .is_some_and(|git_root| git_root.as_path() != root && git_root.starts_with(root))
}
