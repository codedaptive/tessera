//! `rebuild_search`: hand the search sidecar every node the store holds, after a full index.

use super::sink_warning::sink_warning;
use super::SearchSink;
use crate::store::Store;

/// Reads every node from `store` (file by file in path order, each file's nodes in line order) and calls
/// `search.rebuild` with them. Returns the warning for the result when the read or the call failed, `None` when the
/// sidecar took them.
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
    search.rebuild(&nodes).err().map(|err| sink_warning("rebuild", &err))
}
