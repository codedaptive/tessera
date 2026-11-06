//! `check_search`: the startup check of a search sidecar against the store it follows.

use super::rebuild_search::rebuild_search;
use super::sink_warning::sink_warning;
use ::search::search::SearchSink;
use ::store::Store;

/// Run when the builder opens the sidecar of `store`'s index: rebuilds it from the store (`rebuild_search`, which
/// stamps it) when it was `created` by this open, or when its stamp (`SearchSink::stamped`) differs from the
/// store's revision (`Store::revision`), which means a store write committed that the sidecar never got. A sidecar
/// that keeps no stamp (`None`) is left as it is. Returns the warning for the result: the stamp or the revision that
/// could not be read, or the failed rebuild.
pub(in crate::sync) fn check_search(store: &Store, search: &mut dyn SearchSink, created: bool) -> Option<String> {
    if !created {
        let stamped = match search.stamped() {
            Ok(stamped) => stamped,
            Err(err) => return Some(sink_warning("reading its stamp", &err)),
        };
        let revision = match store.revision() {
            Ok(revision) => revision,
            Err(err) => return Some(sink_warning("reading the store's revision", &err.to_string())),
        };
        if stamped.is_none_or(|stamped| stamped == revision) {
            return None;
        }
    }
    rebuild_search(store, search)
}
