//! `insert_nodes`: store nodes, a stored id replaced (the fork's `INSERT OR REPLACE`).

use std::collections::HashMap;

use persistence_kit::{RowStore, StorageError, TypedValue};

use ::shared::Node;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::delete_node_search_counts::delete_node_search_counts;
use crate::database::search_counts::search_counts_pending::search_counts_pending;
use crate::database::search_counts::write_node_search_counts::write_node_search_counts;
use crate::database::segment_vocab::insert_name_segments::insert_name_segments;
use crate::database::segment_vocab::is_segmentable_kind::is_segmentable_kind;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::max_node_row_id::max_node_row_id;
use crate::database::writes::node_values::node_values;

/// Insert each node, counting into `report`. A node with an empty id, name or file path is skipped, as the fork's
/// `insertNode` skips it; of several nodes with one id in `nodes`, only the last is stored. A plain insert is tried
/// first, and only an id already in the table is rewritten with an upsert, so the common path pays none of the
/// Kit's upsert pre-read. Each stored node's BM25 counts are written with it (`write_node_search_counts`); a
/// rewritten id's old counts are deleted first (`delete_node_search_counts`), so only the new ones remain. While the
/// counts are pending (`search_counts_pending`, read once per call) neither runs: `Store::fill_search_counts` builds
/// them all later. A stored node of a segmentable kind (`is_segmentable_kind`: not `file` or `import`) also writes
/// its name's segment rows (`insert_name_segments`), a pair already stored kept; a rewritten id's earlier name keeps
/// its rows, which `Store::prune_name_segment_vocab` drops once no node carries it (the fork's `insertNode` and
/// `updateNode`). A skipped node writes nothing. A plain insert writes `row_id` as one above the highest stored
/// (`max_node_row_id`, read once per call), the rowid SQLite gives it, so `row_id` equals the rowid on every row; the
/// upsert leaves `row_id` out, and the rewritten row keeps both. Inside the caller's transaction: a failed insert
/// undoes only itself.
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
    let counted = !search_counts_pending(rows)?;
    let mut next_row_id = max_node_row_id(rows)? + 1;
    for (index, node) in nodes.iter().enumerate() {
        let empty = node.id.is_empty() || node.name.is_empty() || node.file_path.is_empty();
        if empty || last.get(node.id.as_str()) != Some(&index) {
            report.nodes_skipped += 1;
            continue;
        }
        let mut values = node_values(node)?;
        values.insert("row_id".to_string(), TypedValue::Int(next_row_id));
        match rows.insert("nodes", values) {
            Ok(_) => next_row_id += 1,
            Err(StorageError::DuplicateKey { .. }) => {
                rows.upsert("nodes", node_values(node)?, &["id".to_string()])
                    .map_err(StoreError::Kit)?;
                if counted {
                    delete_node_search_counts(rows, &node.id)?;
                }
            }
            Err(err) => return Err(StoreError::Kit(err)),
        }
        if counted {
            write_node_search_counts(rows, node)?;
        }
        if is_segmentable_kind(node.kind) {
            insert_name_segments(rows, &node.name)?;
        }
        report.nodes += 1;
    }
    Ok(())
}
