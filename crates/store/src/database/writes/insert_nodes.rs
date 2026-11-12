//! `insert_nodes`: store nodes, a stored id replaced (the fork's `INSERT OR REPLACE`).

use std::collections::HashMap;

use persistence_kit::{RowStore, StorageError};

use ::shared::Node;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::delete_node_search_counts::delete_node_search_counts;
use crate::database::search_counts::write_node_search_counts::write_node_search_counts;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::node_values::node_values;

/// Insert each node, counting into `report`. A node with an empty id, name or file path is skipped, as the fork's
/// `insertNode` skips it; of several nodes with one id in `nodes`, only the last is stored. A plain insert is tried
/// first, and only an id already in the table is rewritten with an upsert, so the common path pays none of the
/// Kit's upsert pre-read. Each stored node's BM25 counts are written with it (`write_node_search_counts`); a
/// rewritten id's old counts are deleted first (`delete_node_search_counts`), so only the new ones remain. A skipped
/// node writes nothing. Inside the caller's transaction: a failed insert undoes only itself.
pub(in crate::database) fn insert_nodes(
    rows: &dyn RowStore,
    nodes: &[Node],
    report: &mut BatchReport,
) -> Result<(), StoreError> {
    let last: HashMap<&str, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.as_str(), i))
        .collect();
    for (index, node) in nodes.iter().enumerate() {
        let empty = node.id.is_empty() || node.name.is_empty() || node.file_path.is_empty();
        if empty || last.get(node.id.as_str()) != Some(&index) {
            report.nodes_skipped += 1;
            continue;
        }
        match rows.insert("nodes", node_values(node)?) {
            Ok(_) => {}
            Err(StorageError::DuplicateKey { .. }) => {
                rows.upsert("nodes", node_values(node)?, &["id".to_string()])
                    .map_err(StoreError::Kit)?;
                delete_node_search_counts(rows, &node.id)?;
            }
            Err(err) => return Err(StoreError::Kit(err)),
        }
        write_node_search_counts(rows, node)?;
        report.nodes += 1;
    }
    Ok(())
}
