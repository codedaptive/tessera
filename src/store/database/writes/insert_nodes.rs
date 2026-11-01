//! `insert_nodes`: store nodes, a stored id replaced (the fork's `INSERT OR REPLACE`).

use std::collections::HashMap;

use persistence_kit::{RowStore, StorageError};

use crate::shared::Node;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::writes::batch_report::BatchReport;
use crate::store::database::writes::node_values::node_values;

/// Insert each node, counting into `report`. A node with an empty id, name or file path is skipped, as the fork's
/// `insertNode` skips it; of several nodes with one id in `nodes`, only the last is stored. A plain insert is tried
/// first, and only an id already in the table is rewritten with an upsert, so the common path pays none of the
/// Kit's upsert pre-read. Inside the caller's transaction: a failed insert undoes only itself.
pub(in crate::store::database) fn insert_nodes(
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
            }
            Err(err) => return Err(StoreError::Kit(err)),
        }
        report.nodes += 1;
    }
    Ok(())
}
