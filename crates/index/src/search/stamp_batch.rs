//! `stamp_batch`: stamp the search sidecar with the store's revision in a batch of its own.

use super::sink_warning::sink_warning;
use super::stamp_search::stamp_search;
use ::search::search::SearchSink;
use ::store::Store;

/// After a rebuild of `search` (which clears its stamp): `begin`, `stamp_search` with `store`'s revision, `commit`,
/// so the stamp is written inside a batch, as a sync's is, and the startup check (`check_search`) can tell when the
/// sidecar later misses a store write. Returns the warning for the result when a call or the revision's read failed.
pub(in crate::sync) fn stamp_batch(store: &Store, search: &mut dyn SearchSink) -> Option<String> {
    if let Err(err) = search.begin() {
        return Some(sink_warning("begin", &err));
    }
    if let Some(warning) = stamp_search(store, search) {
        return Some(warning);
    }
    search.commit().err().map(|err| sink_warning("commit", &err))
}
