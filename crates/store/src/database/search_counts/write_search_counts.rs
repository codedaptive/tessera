//! `write_search_counts`: inside a write transaction, store a batch of nodes' BM25 counts.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use persistence_kit::{RowStore, TypedValue};

use ::shared::Node;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::node_search_tokens::node_search_tokens;

/// On `rows` (the caller's transaction): insert each node's `search_lengths` row (its token count, repeats included)
/// in the order of `nodes`, then every node's `search_terms` rows (one per distinct token, with the node's file path)
/// sorted ascending by `(term, file_path, node_id)`. That order is `idx_search_terms_term`'s, so a batch's rows go
/// into the index in sequence rather than node by node. The nodes must have distinct ids and no count rows yet: a
/// stored id's rows are deleted first (`delete_node_search_counts`). The first failing insert's error is returned.
pub(in crate::database) fn write_search_counts(
    rows: &dyn RowStore,
    nodes: &[&Node],
) -> Result<(), StoreError> {
    let text = |value: &str| TypedValue::Text(value.to_string());
    let mut terms: Vec<(String, &str, &str)> = Vec::new();
    for node in nodes {
        let tokens = node_search_tokens(node);
        rows.insert(
            "search_lengths",
            BTreeMap::from([
                ("node_id".to_string(), text(&node.id)),
                ("file_path".to_string(), text(&node.file_path)),
                (
                    "length".to_string(),
                    TypedValue::Int(i64::try_from(tokens.len()).unwrap_or(i64::MAX)),
                ),
            ]),
        )
        .map_err(StoreError::Kit)?;
        terms.extend(
            tokens
                .into_iter()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(|term| (term, node.file_path.as_str(), node.id.as_str())),
        );
    }
    // Distinct ids make every tuple distinct, so an unstable sort gives the one order.
    terms.sort_unstable();
    for (term, file_path, node_id) in terms {
        rows.insert(
            "search_terms",
            BTreeMap::from([
                ("node_id".to_string(), text(node_id)),
                ("term".to_string(), text(&term)),
                ("file_path".to_string(), text(file_path)),
            ]),
        )
        .map_err(StoreError::Kit)?;
    }
    Ok(())
}
