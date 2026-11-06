//! `notify_search`: hand the search sidecar one sync batch, after the store has committed it.

use super::sink_warning::sink_warning;
use super::stamp_search::stamp_search;
use ::search::search::SearchSink;
use ::store::Store;

/// One sync batch for `search`: `begin`, `replace_file` for each of `replaced` with the nodes `store` now holds for it,
/// `remove_file` for each of `removed`, `stamp` with the store's revision (`stamp_search`), then `commit`. Nothing is
/// called when both lists are empty, so the stamp stays where it was; had the store's revision moved anyway, the
/// startup check (`check_search`) rebuilds the sidecar. The first failure (a call, or reading a file's nodes or the
/// revision) ends the batch without `commit` and is returned as the warning for the result; `None` when the batch was
/// committed or there was nothing to send.
pub(in crate::sync) fn notify_search(
    store: &Store,
    search: &mut dyn SearchSink,
    replaced: &[String],
    removed: &[String],
) -> Option<String> {
    if replaced.is_empty() && removed.is_empty() {
        return None;
    }
    if let Err(err) = search.begin() {
        return Some(sink_warning("begin", &err));
    }
    for path in replaced {
        let nodes = match store.nodes_by_file(path) {
            Ok(nodes) => nodes,
            Err(err) => return Some(sink_warning(&format!("reading the nodes of {path}"), &err.to_string())),
        };
        if let Err(err) = search.replace_file(path, &nodes) {
            return Some(sink_warning(&format!("replace_file {path}"), &err));
        }
    }
    for path in removed {
        if let Err(err) = search.remove_file(path) {
            return Some(sink_warning(&format!("remove_file {path}"), &err));
        }
    }
    if let Some(warning) = stamp_search(store, search) {
        return Some(warning);
    }
    search.commit().err().map(|err| sink_warning("commit", &err))
}
