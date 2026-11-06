//! `store_nodes`: every node a store holds, for the search sidecar's rebuild and compaction.

use ::shared::Node;
use ::store::Store;
use ::store::StoreError;

/// Every node in `store`, file by file in path order (`Store::all_files`), each file's nodes in line order
/// (`Store::nodes_by_file`): what the sidecar's `rebuild` (`rebuild_search`) and its compaction take. Returns the
/// first store error.
pub(in crate::sync) fn store_nodes(store: &Store) -> Result<Vec<Node>, StoreError> {
    let mut nodes = Vec::new();
    for file in store.all_files()? {
        nodes.extend(store.nodes_by_file(&file.path)?);
    }
    Ok(nodes)
}
