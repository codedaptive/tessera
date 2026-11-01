//! `incoming_edges`: a file's stored nodes and the edges other files point at them with.

use std::collections::{HashMap, HashSet};

use super::incoming_edge::IncomingEdge;
use crate::shared::Node;
use crate::store::{Store, StoreError};

/// The nodes `store` holds for `path`, and every edge into them whose source is a node of another file, with that
/// node's file and language. Read before the file's rows are deleted: `delete_file_rows` removes these edges with
/// the nodes, and the sync either moves them to the node that replaces their target or turns them back into
/// references. An edge whose source node is not stored is left out (there is nothing to resurrect it from).
pub(super) fn incoming_edges(store: &Store, path: &str) -> Result<(Vec<Node>, Vec<IncomingEdge>), StoreError> {
    let prior = store.nodes_by_file(path)?;
    if prior.is_empty() {
        return Ok((prior, Vec::new()));
    }
    let own: HashSet<&str> = prior.iter().map(|n| n.id.as_str()).collect();
    let ids: Vec<&str> = prior.iter().map(|n| n.id.as_str()).collect();
    let foreign: Vec<_> = store
        .edges_into(&ids, &[])?
        .into_iter()
        .filter(|e| !own.contains(e.source.as_str()))
        .collect();
    if foreign.is_empty() {
        return Ok((prior, Vec::new()));
    }
    let mut seen = HashSet::new();
    let source_ids: Vec<&str> = foreign
        .iter()
        .map(|e| e.source.as_str())
        .filter(|id| seen.insert(*id))
        .collect();
    let sources: HashMap<String, Node> = store
        .nodes_by_ids(&source_ids)?
        .into_iter()
        .map(|n| (n.id.clone(), n))
        .collect();
    let incoming = foreign
        .into_iter()
        .filter_map(|edge| {
            let source = sources.get(&edge.source)?;
            let (source_file, source_language) = (source.file_path.clone(), source.language);
            Some(IncomingEdge { edge, source_file, source_language })
        })
        .collect();
    Ok((prior, incoming))
}
