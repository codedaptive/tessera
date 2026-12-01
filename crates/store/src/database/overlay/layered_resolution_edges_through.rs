//! `LayeredStore::layered_resolution_edges_through`: resolution edges written through names, with each target's
//! file, over a stack.

use std::collections::{HashMap, HashSet};

use ::shared::{EdgeKind, Provenance};

use super::layered_row_ids::LayeredRowIds;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;
use crate::database::reads::json_ref_name::json_ref_name;
use crate::database::reads::resolution_edge::ResolutionEdge;
use crate::database::reads::through_names::through_names;

impl LayeredStore {
    /// `Store::resolution_edges_through` over the merged view: the source nodes are the merged `nodes_by_file` answer
    /// for `file_path`, and their edges the merged view's (`edges_out_of_with_ids`), less `contains` and heuristic
    /// edges (NULL provenance kept), whose `refName` passes `through_names`. The `refName` is read from the edge's
    /// metadata written back as JSON text, which is the text a store writes for it (`edge_to_columns`). Both
    /// endpoints must be in the merged view; each target's file is the merged view's. Each edge carries its layered
    /// id: a base edge keeps its id and this layer's own edge is `encode(depth, local)`, the ids the handle's row-id
    /// writes take. Runs the pin check (`shadowed_reads`). Order is unspecified, as the `Store` form's.
    pub(in crate::database) fn layered_resolution_edges_through(
        &self,
        file_path: &str,
        names: &[&str],
    ) -> Result<Vec<(ResolutionEdge, String)>, StoreError> {
        self.shadowed_reads()?;
        let wanted: HashSet<&str> = names.iter().copied().collect();
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let sources: HashMap<String, _> = self
            .nodes_by_file(file_path)?
            .into_iter()
            .map(|node| (node.id, (node.file_path, node.language)))
            .collect();
        let ids: Vec<&str> = sources.keys().map(String::as_str).collect();
        let edges: Vec<_> = self
            .edges_out_of_with_ids(&ids)?
            .into_iter()
            .filter(|(_, edge)| edge.kind != EdgeKind::Contains && edge.provenance != Some(Provenance::Heuristic))
            .filter(|(_, edge)| {
                let metadata = edge.metadata.as_ref().and_then(|map| serde_json::to_string(map).ok());
                metadata.and_then(|text| json_ref_name(&text)).is_some_and(|name| through_names(&name, &wanted))
            })
            .collect();
        let target_ids: Vec<&str> = edges.iter().map(|(_, edge)| edge.target.as_str()).collect();
        let targets: HashMap<String, String> =
            self.nodes_by_ids(&target_ids)?.into_iter().map(|node| (node.id, node.file_path)).collect();
        Ok(edges
            .into_iter()
            .filter_map(|(edge_id, edge)| {
                let (source_file_path, source_language) = sources.get(&edge.source)?.clone();
                let target_file_path = targets.get(&edge.target)?.clone();
                Some((ResolutionEdge { edge_id, edge, source_file_path, source_language }, target_file_path))
            })
            .collect())
    }
}
