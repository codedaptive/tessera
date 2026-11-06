//! `rebuild_search`: hand the search sidecar every node the store holds, after a full index.

use super::sink_warning::sink_warning;
use super::stamp_batch::stamp_batch;
use super::store_nodes::store_nodes;
use ::search::search::SearchSink;
use ::store::Store;

/// Reads every node from `store` (`store_nodes`: file by file in path order, each file's nodes in line order) and
/// calls `search.rebuild` with them, then stamps the store's revision in a batch of its own (`stamp_batch`). Returns
/// the warning for the result when a read or a call failed, `None` when the sidecar took them.
pub(in crate::sync) fn rebuild_search(store: &Store, search: &mut dyn SearchSink) -> Option<String> {
    let nodes = match store_nodes(store) {
        Ok(nodes) => nodes,
        Err(err) => return Some(sink_warning("reading the nodes to rebuild from", &err.to_string())),
    };
    if let Err(err) = search.rebuild(&nodes) {
        return Some(sink_warning("rebuild", &err));
    }
    stamp_batch(store, search)
}
