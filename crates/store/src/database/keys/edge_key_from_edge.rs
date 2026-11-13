//! `EdgeKey` from `&Edge`: an edge's unique key.

use ::shared::Edge;

use super::edge_key::EdgeKey;

impl From<&Edge> for EdgeKey {
    /// The key columns of `edge`; its metadata and provenance are not part of the key.
    fn from(edge: &Edge) -> Self {
        EdgeKey {
            source: edge.source.clone(),
            target: edge.target.clone(),
            kind: edge.kind,
            line: edge.line,
            col: edge.column,
        }
    }
}
