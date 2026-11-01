//! `rebuild_search`: hand the search sidecar every node the store holds, after a full index.

use super::sink_warning::sink_warning;
use super::stamp_search::stamp_search;
use super::SearchSink;
use crate::store::Store;

/// Reads every node from `store` (file by file in path order, each file's nodes in line order) and calls
/// `search.rebuild` with them, then stamps the store's revision in a batch of its own (`begin`, `stamp_search`,
/// `commit`): the stamp is written inside a batch, as a sync's is. Returns the warning for the result when a read or
/// a call failed, `None` when the sidecar took them.
pub(in crate::sync) fn rebuild_search(store: &Store, search: &mut dyn SearchSink) -> Option<String> {
    let mut nodes = Vec::new();
    let files = match store.all_files() {
        Ok(files) => files,
        Err(err) => return Some(sink_warning("reading the files to rebuild from", &err.to_string())),
    };
    for file in files {
        match store.nodes_by_file(&file.path) {
            Ok(found) => nodes.extend(found),
            Err(err) => return Some(sink_warning("reading the nodes to rebuild from", &err.to_string())),
        }
    }
    if let Err(err) = search.rebuild(&nodes) {
        return Some(sink_warning("rebuild", &err));
    }
    if let Err(err) = search.begin() {
        return Some(sink_warning("begin", &err));
    }
    if let Some(warning) = stamp_search(store, search) {
        return Some(warning);
    }
    search.commit().err().map(|err| sink_warning("commit", &err))
}
