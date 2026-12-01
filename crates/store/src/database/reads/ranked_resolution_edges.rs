//! `ranked_resolution_edges`: the ceiling, kept names and order of `resolution_edges_by_target_name`.

use std::collections::{BTreeMap, HashMap};

use ::shared::{Edge, Language};

use crate::database::base::store_error::StoreError;
use crate::database::reads::kept_target_names::kept_target_names;
use crate::database::reads::resolution_edge::ResolutionEdge;

/// The edges into nodes named `names`, each `(edge id, edge)` of `edges` with its target in `targets` (target id ->
/// (name, position)), kept, paired and ordered as `resolution_edges_by_target_name` answers:
/// - each name counts its edges up to `counted_up_to_edge_id` (all of them without one), and the names
///   `kept_target_names` keeps under `per_name_ceiling` stay; the other names' edges go;
/// - each kept edge is paired with its source node's (file, language) from `sources`, which is asked once with the
///   kept edges; an edge whose source has no entry is dropped;
/// - order: the name's rank in the kept names, then the target's position, then edge kind (byte-wise), then edge id.
pub(in crate::database) fn ranked_resolution_edges(
    names: &[&str],
    per_name_ceiling: usize,
    counted_up_to_edge_id: Option<i64>,
    targets: &HashMap<String, (String, i64)>,
    mut edges: Vec<(i64, Edge)>,
    sources: impl FnOnce(&[(i64, Edge)]) -> Result<HashMap<String, (String, Language)>, StoreError>,
) -> Result<Vec<ResolutionEdge>, StoreError> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (id, edge) in &edges {
        if counted_up_to_edge_id.map_or(true, |last| *id <= last) {
            *counts.entry(targets[&edge.target].0.as_str()).or_default() += 1;
        }
    }
    let rank: HashMap<String, usize> = kept_target_names(names, &counts, per_name_ceiling)
        .into_iter()
        .enumerate()
        .map(|(position, name)| (name, position))
        .collect();
    edges.retain(|(_, edge)| rank.contains_key(&targets[&edge.target].0));
    let sources = sources(&edges)?;
    let mut found: Vec<ResolutionEdge> = edges
        .into_iter()
        .filter_map(|(edge_id, edge)| {
            let (file, language) = sources.get(&edge.source)?.clone();
            Some(ResolutionEdge {
                edge_id,
                edge,
                source_file_path: file,
                source_language: language,
            })
        })
        .collect();
    found.sort_by_cached_key(|e| {
        let (name, position) = &targets[&e.edge.target];
        (rank[name], *position, e.edge.kind.as_str(), e.edge_id)
    });
    Ok(found)
}
