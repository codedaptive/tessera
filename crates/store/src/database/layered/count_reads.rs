//! `CountReads`: row counts.

use ::shared::{EdgeKind, Language, NodeKind};

use crate::database::base::store_error::StoreError;
use crate::database::counts::GraphCounts;

/// The counts readers read today: graph's `StoreGraphReader` (crates/graph/src/graph/store_reader), resolve's
/// store driver (crates/resolve/src/store_driver/resolve_store_references_with_progress.rs) and the status tool
/// (crates/tool-status/src/handlers/status/read_status_facts_with_measure.rs). On a single layer each method
/// answers as the `Store` method of the same name.
pub trait CountReads {
    fn counts(&self) -> Result<GraphCounts, StoreError>;
    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError>;
    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError>;
    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError>;
}
