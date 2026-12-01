//! `release_vanished_roots`: release the held roots whose index is gone (fork 4fdda779 teardown.ts `indexVanished`
//! and `releaseVanishedRoots`).

use std::path::Path;

use ::store::location::database_path;

/// The fork's `releaseVanishedRoots`: calls `release` on each root in `held` whose folder or index database no
/// longer exists (another process tore it down, the worktree was removed, or it was deleted by hand), one at a time,
/// and returns those roots in `held`'s order. Deletes nothing.
pub(super) fn release_vanished_roots(held: &[String], release: &dyn Fn(&str)) -> Vec<String> {
    held.iter()
        .filter(|root| index_vanished(Path::new(root)))
        .inspect(|root| release(root))
        .cloned()
        .collect()
}

/// The fork's `indexVanished`: the root, or its index database, does not exist.
fn index_vanished(root: &Path) -> bool {
    !root.exists() || !database_path(root).exists()
}
