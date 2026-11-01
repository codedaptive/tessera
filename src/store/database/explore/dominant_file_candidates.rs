//! `dominant_file_candidates`: all files ranked by in-file edge count, then binary path.

use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::projected::projected;
use crate::store::database::query::text_column::text_column;
use persistence_kit::{RowStore, StoragePredicate};
use std::collections::HashMap;

/// The Kit has no joins/aggregate expressions: read the edges once first, build one id-to-path map, and count.
/// Aggregation is linear in nodes plus edges, followed by sorting the file counts; sampled SQLite statistics
/// cannot create a quadratic node-pair join. Missing endpoints and cross-file edges are excluded; all kinds count.
pub(in crate::store::database) fn dominant_file_candidates(
    rows: &dyn RowStore,
) -> Result<Vec<(String, usize)>, StoreError> {
    let edges = projected(
        rows,
        "edges",
        &["source", "target"],
        &StoragePredicate::IsTrue,
    )?;
    let nodes = projected(
        rows,
        "nodes",
        &["id", "file_path"],
        &StoragePredicate::IsTrue,
    )?;
    let mut paths = HashMap::with_capacity(nodes.len());
    for node in &nodes {
        paths.insert(text_column(node, "id")?, text_column(node, "file_path")?);
    }
    let mut counts = HashMap::new();
    for edge in &edges {
        let source = paths.get(text_column(edge, "source")?);
        let target = paths.get(text_column(edge, "target")?);
        if let (Some(source), Some(target)) = (source, target) {
            if source == target {
                *counts.entry((*source).to_string()).or_insert(0usize) += 1;
            }
        }
    }
    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_unstable_by(|(left, a), (right, b)| b.cmp(a).then_with(|| left.cmp(right)));
    Ok(ranked)
}
