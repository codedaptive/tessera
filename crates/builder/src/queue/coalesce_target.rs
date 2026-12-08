//! `coalesce_target`: the waiting job a new one shares (the fork's `coalesceKey`).

use super::{JobKind, QueuedJob};

/// The waiting `Sync` of `root` under `folder` a new `Sync` of the same root and folder joins instead of queuing a
/// second, as the fork's `sync:<root>` coalesce key does, with the index folder added to the key (SPEC rule 39): a
/// sync of the root under another folder syncs another index, so it waits as its own job. Only waiting jobs are
/// shared: a running sync may already have read past the change the caller wants seen, so a sync asked for while
/// one runs waits as its own job. Other kinds never coalesce (a watch sync carries its own paths, a catch-up its
/// own retry count).
pub(super) fn coalesce_target<'a>(
    waiting: &'a [QueuedJob],
    kind: JobKind,
    root: &str,
    folder: Option<&str>,
) -> Option<&'a QueuedJob> {
    if kind != JobKind::Sync {
        return None;
    }
    waiting
        .iter()
        .find(|job| job.kind == JobKind::Sync && job.root == root && job.folder.as_deref() == folder)
}
