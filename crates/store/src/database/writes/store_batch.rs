//! `StoreBatch`: rows to write in one transaction.

use ::shared::Edge;
use ::shared::FileRecord;
use ::shared::Node;
use ::shared::UnresolvedReference;

/// What one `Store::write_batch` writes, normally one file's extraction (the fork's `storeFileBundle`): its nodes,
/// edges, unresolved references and file record. Any part may be empty.
#[derive(Debug, Clone, Copy, Default)]
pub struct StoreBatch<'a> {
    /// Nodes; a node whose id is already stored replaces it.
    pub nodes: &'a [Node],
    /// Edges; an edge already stored (same source, target, kind, line and column) is kept and this one skipped.
    pub edges: &'a [Edge],
    /// Unresolved references, stored as pending; their `row_id` is ignored and assigned by the database.
    pub references: &'a [UnresolvedReference],
    /// File records; a path already stored is replaced.
    pub files: &'a [FileRecord],
}
