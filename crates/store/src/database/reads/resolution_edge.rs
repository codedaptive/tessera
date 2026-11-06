//! `ResolutionEdge`: a stored edge with its row id and where its source node is.

use ::shared::Edge;
use ::shared::Language;

/// One `edges` row as `Store::resolution_edges_by_target_name` reads it (the fork's `Edge & { edgeId,
/// sourceFilePath, sourceLanguage }`): what a sync needs to turn the edge back into the reference it was resolved
/// from, and to delete it by `edge_id` (`Store::delete_edges_by_id`).
#[derive(Debug, Clone, PartialEq)]
pub struct ResolutionEdge {
    /// The row's `id` (SQLite's row key): positive, unique, higher for an edge stored later.
    pub edge_id: i64,
    /// The edge.
    pub edge: Edge,
    /// The file of the edge's source node.
    pub source_file_path: String,
    /// The language of the edge's source node.
    pub source_language: Language,
}
