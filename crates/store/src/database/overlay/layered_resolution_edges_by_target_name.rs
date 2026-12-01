//! `LayeredStore::layered_resolution_edges_by_target_name`: the resolution edges into nodes of given names over a
//! stack.

use std::collections::{HashMap, HashSet};

use ::shared::Provenance;

use super::layered_row_ids::LayeredRowIds;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;
use crate::database::reads::ranked_resolution_edges::ranked_resolution_edges;
use crate::database::reads::resolution_edge::ResolutionEdge;

impl LayeredStore {
    /// `Store::resolution_edges_by_target_name` over the merged view. The targets are the merged `nodes_by_name`
    /// answer for each distinct name, and their edges the merged view's (`edges_into_with_ids`), less heuristic edges
    /// (NULL provenance kept), each with its layered id: a base edge keeps its id and this layer's own edge is
    /// `encode(depth, local)`, the ids the handle's row-id writes take. `counted_up_to_edge_id` is compared with those
    /// ids; the handle's watermark (`max_edge_id`) is in the same space. The count, kept names and order are
    /// `ranked_resolution_edges`, with each source's file and language from the merged `nodes_by_ids`: an edge whose
    /// source node the merged view lacks counts but is not returned. A target's place in the order is its node row,
    /// as the `Store` form's: its layered node row id (`LayeredRowIds::node_row_ids`), the id the merged node catalog
    /// gives it, so targets fall in the order one index synced with the same changes numbers its node rows. Runs the
    /// pin check (`shadowed_reads`).
    pub(in crate::database) fn layered_resolution_edges_by_target_name(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        counted_up_to_edge_id: Option<i64>,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        self.shadowed_reads()?;
        let mut named: HashMap<String, String> = HashMap::new();
        let mut seen = HashSet::new();
        for name in names.iter().copied().filter(|name| seen.insert(*name)) {
            named.extend(self.nodes_by_name(name)?.into_iter().map(|node| (node.id, name.to_owned())));
        }
        let named_ids: Vec<&str> = named.keys().map(String::as_str).collect();
        // Target id -> (name, layered node row id).
        let targets: HashMap<String, (String, i64)> = self
            .node_row_ids(&named_ids)?
            .into_iter()
            .filter_map(|(row_id, id)| {
                let name = named.get(&id)?.clone();
                Some((id, (name, row_id)))
            })
            .collect();
        let ids: Vec<&str> = targets.keys().map(String::as_str).collect();
        let edges: Vec<_> = self
            .edges_into_with_ids(&ids)?
            .into_iter()
            .filter(|(_, edge)| edge.provenance != Some(Provenance::Heuristic))
            .collect();
        ranked_resolution_edges(names, per_name_ceiling, counted_up_to_edge_id, &targets, edges, |kept| {
            let sources: Vec<&str> = kept.iter().map(|(_, edge)| edge.source.as_str()).collect();
            Ok(self
                .nodes_by_ids(&sources)?
                .into_iter()
                .map(|node| (node.id, (node.file_path, node.language)))
                .collect())
        })
    }
}
