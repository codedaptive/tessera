//! `replay_batch`: apply a batch's held calls to the sidecar and the delta tier.

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::RowStore;

use super::batch_op::BatchOp;
use super::retire_docs::retire_docs;
use ::shared::Node;
use ::store::node_search_tokens;
use crate::search::corpus::doc_row::doc_row;
use crate::search::corpus::doc_tier::DocTier;
use crate::search::corpus::search_meta::SearchMeta;

/// Apply `ops` in order through `rows` and `delta`, counting into `meta`. A `Remove` retires the file's live nodes
/// (`retire_docs`). A `Replace` retires the file's earlier live nodes and any live node with one of its ids, then
/// posts each node in the delta tier under `store::node_search_tokens`, records it in `search_docs` under the path,
/// and counts it in the live totals. The first error stops the replay.
pub(super) fn replay_batch(
    rows: &dyn RowStore,
    delta: &InvertedIndexStore,
    meta: &mut SearchMeta,
    ops: &[BatchOp],
) -> Result<(), String> {
    for op in ops {
        match op {
            BatchOp::Remove { path } => retire_docs(rows, delta, meta, path, &[])?,
            BatchOp::Replace { path, nodes } => post_file(rows, delta, meta, path, nodes)?,
        }
    }
    Ok(())
}

/// One `Replace`: retire what the file's nodes replace, then post and record each node.
fn post_file(
    rows: &dyn RowStore,
    delta: &InvertedIndexStore,
    meta: &mut SearchMeta,
    path: &str,
    nodes: &[Node],
) -> Result<(), String> {
    let ids: Vec<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
    retire_docs(rows, delta, meta, path, &ids)?;
    for node in nodes {
        let tokens = node_search_tokens(node);
        let length = tokens.len() as i64;
        delta
            .index(&node.id, &tokens, "")
            .map_err(|err| format!("search sidecar: posting {}: {err}", node.id))?;
        rows.upsert(
            "search_docs",
            doc_row(&node.id, path, length, DocTier::Delta),
            &["node_id".to_string()],
        )
        .map_err(|err| format!("search sidecar: recording {}: {err}", node.id))?;
        meta.documents += 1;
        meta.total_tokens += length;
    }
    Ok(())
}
