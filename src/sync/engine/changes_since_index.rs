//! `changes_since_index`: read-only status counts against the index using the fork's full-scan fallback.

use std::path::Path;
use std::sync::Mutex;
use std::thread::JoinHandle;

use super::bounded_measurement::bounded_measurement;
use super::classify_discovered_path::classify_discovered_path;
use super::path_change::PathChange;
use super::whole_tree_candidates::whole_tree_candidates;
use super::{ChangesSinceIndexOptions, PendingChangeCounts};
use crate::store::{Store, StoreError};

// Like the fork, status probes share a two-worker budget, including abandoned scans through true worker exit.
static ACTIVE_MEASUREMENTS: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());

/// The fork's status count (`measurePendingChanges` over `getChangedFiles`, `src/mcp/index-freshness.ts` and
/// `src/extraction/index.ts`): added, modified and removed files against the index, using `options.scan` and
/// content hashes as extraction does. Unlike per-path sync reconciliation, a discovered file whose read fails is
/// skipped, even if lost after discovery. A tracked file discovery no longer lists, including an excluded file or
/// one replaced by a directory, is removed.
///
/// Reads index rows only: pass a `Store::open_reader` handle. The worker opens its own reader of `store.path()` so
/// it can own the connection without borrowing the caller past the deadline. No write handle, migration or sync is
/// invoked; SQLite may create WAL/shared-memory sidecars when opening the reader.
///
/// `Ok(None)` means unknown, never a partial count: the deadline expired, both worker slots are occupied, the
/// registry is busy or poisoned, or the worker could not start or ended without an answer. The default bound is
/// eight seconds; zero returns at entry.
/// Store reads, discovery and classification run off-thread, so blocking any of them does not postpone the answer.
/// After a timeout, a worker stops at its next checkpoint; its slot remains occupied until the thread exits.
/// A store read error received before the deadline is returned as `Err` (the fork's status maps it to unknown).
///
/// This uses the fork's full-scan fallback rather than git's stamp-based candidate shortcut. Discovery still uses
/// the project's gitignore, include, exclude and extension settings, just as `sync_repo` does.
pub fn changes_since_index(
    root: &Path,
    store: &Store,
    options: &ChangesSinceIndexOptions<'_>,
) -> Result<Option<PendingChangeCounts>, StoreError> {
    let root = root.to_path_buf();
    let database = store.path().to_path_buf();
    let scan = options.scan.clone();
    bounded_measurement(&ACTIVE_MEASUREMENTS, options.timeout, options.clock, move |progress| {
        if progress.send(Ok(None)).is_err() {
            return Ok(None);
        }
        let reader = Store::open_reader(&database)?;
        let (candidates, _) = whole_tree_candidates(&root, reader.file_hashes()?, &scan);
        let mut counts = PendingChangeCounts::default();
        for c in &candidates {
            if progress.send(Ok(None)).is_err() {
                return Ok(None);
            }
            match classify_discovered_path(&root, &c.path, c.tracked_hash.as_deref(), c.in_scope) {
                PathChange::Added => counts.added += 1,
                PathChange::Modified => counts.modified += 1,
                PathChange::Removed => counts.removed += 1,
                PathChange::Unchanged | PathChange::Absent | PathChange::Unreadable(_) => {}
            }
        }
        Ok(Some(counts))
    })
}
