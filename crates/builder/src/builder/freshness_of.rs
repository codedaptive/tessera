//! `freshness_of`: a hold's watcher state as the server is told it.

use super::hold::Hold;
use super::BuilderFreshness;

/// The fork's `freshnessOf`: the hold's watcher state, root named by `key`. A hold with no watcher (another process
/// owns the root, or watching is off) is not watching and has nothing pending.
pub(super) fn freshness_of(key: &str, hold: &Hold) -> BuilderFreshness {
    let watch = hold.watch.as_ref();
    BuilderFreshness {
        root: key.to_string(),
        watching: watch.is_some_and(|w| w.is_active()),
        degraded_reason: watch.and_then(|w| w.degraded_reason()),
        recovering: watch.is_some_and(|w| w.is_recovering_from_lock()),
        pending_files: watch.map(|w| w.pending_files().into_iter().map(|file| file.path).collect()).unwrap_or_default(),
    }
}
