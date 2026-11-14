//! `LayeredStore::merged_dominant_file`: the dominant-file heuristic over the stack's merged rows.

use std::collections::{BTreeSet, HashMap};

use ::shared::FileRecord;

use super::layered_store::LayeredStore;
use super::merged_edges::merged_edges;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::explore::is_low_value_file::is_low_value_file;
use crate::database::explore::DominantFileResult;

/// Catalog rows read per page while mapping node ids to files.
const CATALOG_PAGE: usize = 10_000;

/// Fewer in-file edges than this is not a meaningful core (`compute_dominant_file`'s floor).
const EDGE_FLOOR: usize = 20;

impl LayeredStore {
    /// `Store::dominant_file`'s answer for one index holding the stack's merged rows. A per-file count does not
    /// split across layers (an edge counts only when both its endpoints are in one file, and those nodes may come
    /// from either layer), so it is computed again here: every merged edge whose endpoints are merged nodes of one
    /// file counts for that file; files rank by count descending, then path; the first two that are not low-value
    /// (`is_low_value_file`, with `files` giving the generated flags) are kept, and the first must reach 20.
    pub(in crate::database) fn merged_dominant_file(
        &self,
        shadow: &ShadowedReads,
        files: &[FileRecord],
    ) -> Result<Option<DominantFileResult>, StoreError> {
        let paths = self.merged_node_paths(shadow)?;
        let edges = merged_edges(shadow, self.base.edges_of_kind(&[])?, self.overlay.edges_of_kind(&[])?);
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for edge in &edges {
            if let (Some(source), Some(target)) = (paths.get(&edge.source), paths.get(&edge.target)) {
                if source == target {
                    *counts.entry(source.as_str()).or_insert(0) += 1;
                }
            }
        }
        let mut ranked: Vec<_> = counts.into_iter().collect();
        ranked.sort_unstable_by(|(left, a), (right, b)| b.cmp(a).then_with(|| left.cmp(right)));
        let generated: BTreeSet<String> = files
            .iter()
            .filter(|file| file.generated == Some(true))
            .map(|file| file.path.clone())
            .collect();
        let mut kept = ranked.into_iter().filter(|(path, _)| !is_low_value_file(path, &generated));
        let Some((path, edge_count)) = kept.next().filter(|(_, count)| *count >= EDGE_FLOOR) else {
            return Ok(None);
        };
        Ok(Some(DominantFileResult {
            file_path: path.to_string(),
            edge_count,
            next_edge_count: kept.next().map_or(0, |(_, count)| count),
        }))
    }

    /// Each merged node's file, by node id, read from the merged catalog page by page.
    fn merged_node_paths(&self, shadow: &ShadowedReads) -> Result<HashMap<String, String>, StoreError> {
        let mut paths = HashMap::new();
        let mut after = 0;
        loop {
            let page = self.merged_catalog_after(shadow, after, CATALOG_PAGE)?;
            let Some(last) = page.last() else { return Ok(paths) };
            after = last.row_id;
            paths.extend(page.into_iter().map(|row| (row.id, row.file_path)));
        }
    }
}
