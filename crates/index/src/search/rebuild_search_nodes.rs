//! `rebuild_search_nodes`: hand the search sidecar every node the store holds, without stamping it.

use super::sink_warning::sink_warning;
use super::store_nodes_with::store_nodes_with;
use ::search::search::SearchSink;
use ::store::Store;

/// Reads every node from `store` (`store_nodes_with`: file by file in path order, each file's nodes in line order,
/// calling `on_file` after each file's read) and calls `search.rebuild` with them. Stamps nothing: the caller stamps
/// the revision it wants (`stamp_batch`).
/// Returns the warning for the result when the read or the call failed, `None` when the sidecar took them.
pub(crate) fn rebuild_search_nodes(
    store: &Store,
    search: &mut dyn SearchSink,
    on_file: &mut dyn FnMut(),
) -> Option<String> {
    let nodes = match store_nodes_with(store, on_file) {
        Ok(nodes) => nodes,
        Err(err) => return Some(sink_warning("reading the nodes to rebuild from", &err.to_string())),
    };
    search.rebuild(&nodes).err().map(|err| sink_warning("rebuild", &err))
}
