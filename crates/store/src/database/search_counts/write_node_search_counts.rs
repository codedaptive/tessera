//! `write_node_search_counts`: inside a write transaction, store one node's BM25 counts.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use persistence_kit::{RowStore, TypedValue};

use ::shared::Node;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::node_search_tokens::node_search_tokens;

/// Insert the node's `search_lengths` row (its token count, repeats included) and one `search_terms` row per
/// distinct token, each with the node's file path, on `rows` (the caller's transaction). The node must have no count
/// rows yet: a stored id's rows are deleted first (`delete_node_search_counts`).
pub(in crate::database) fn write_node_search_counts(
    rows: &dyn RowStore,
    node: &Node,
) -> Result<(), StoreError> {
    let tokens = node_search_tokens(node);
    let text = |value: &str| TypedValue::Text(value.to_string());
    let length = i64::try_from(tokens.len()).unwrap_or(i64::MAX);
    rows.insert(
        "search_lengths",
        BTreeMap::from([
            ("node_id".to_string(), text(&node.id)),
            ("file_path".to_string(), text(&node.file_path)),
            ("length".to_string(), TypedValue::Int(length)),
        ]),
    )
    .map_err(StoreError::Kit)?;
    for term in tokens.iter().collect::<BTreeSet<_>>() {
        rows.insert(
            "search_terms",
            BTreeMap::from([
                ("node_id".to_string(), text(&node.id)),
                ("term".to_string(), text(term)),
                ("file_path".to_string(), text(&node.file_path)),
            ]),
        )
        .map_err(StoreError::Kit)?;
    }
    Ok(())
}
