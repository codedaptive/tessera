//! `write_merged_rows`: write a batch into an overlay, an edge the base already shows counted as a duplicate.

use persistence_kit::RowStore;

use ::shared::Edge;

use super::overlay_base::OverlayBase;
use super::shadow_with_paths::shadow_with_paths;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_edge_keys::visible_base_edge_keys;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::write_rows::write_rows;

/// Write `batch` on `rows` (the caller's overlay transaction) as `write_rows` does, over a base of which `shadow`
/// hides what the overlay hides before the batch. The batch's `files` rows shadow their paths, so the base edges at
/// those paths' nodes are hidden once it is written; an edge whose key a base edge still shows is not written and is
/// counted in `duplicate_edges`, as a single index keeps the edge it already holds. The rest is the overlay's own
/// `write_rows`, whose counts it reports.
pub(in crate::database) fn write_merged_rows(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    batch: &StoreBatch,
) -> Result<BatchReport, StoreError> {
    let paths: Vec<&str> = batch.files.iter().map(|file| file.path.as_str()).collect();
    let shadow = shadow_with_paths(base, shadow, &paths)?;
    let shown = visible_base_edge_keys(base, &shadow, batch.edges.iter().map(|edge| edge.source.as_str()))?;
    let (held, edges): (Vec<&Edge>, Vec<&Edge>) =
        batch.edges.iter().partition(|edge| shown.contains(&EdgeKey::from(*edge)));
    let edges: Vec<Edge> = edges.into_iter().cloned().collect();
    let mut report = write_rows(rows, &StoreBatch { edges: &edges, ..*batch })?;
    report.duplicate_edges += held.len();
    Ok(report)
}
