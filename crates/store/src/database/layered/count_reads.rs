//! `CountReads`: row counts.

use ::shared::{EdgeKind, Language, NodeKind};

use crate::database::base::store_error::StoreError;
use crate::database::counts::GraphCounts;

/// The row counts: those readers read today, for graph's `StoreGraphReader` (crates/graph/src/graph/store_reader),
/// resolve's store driver (crates/resolve/src/store_driver/resolve_store_references_with_progress.rs) and the
/// status tool (crates/tool-status/src/handlers/status/read_status_facts_with_measure.rs), and
/// `parsed_file_counts`, which no reader reads yet. On a single layer each method answers as the `Store` method of
/// the same name.
pub trait CountReads {
    fn counts(&self) -> Result<GraphCounts, StoreError>;
    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError>;
    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError>;
    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError>;
    /// `(language, files, parsed)` for each language with at least one file, ordered by the language's text;
    /// `Store` answers as `Store::parsed_file_counts`. The empty default is S-102's add step, temporary, kept only
    /// by test fakes (sync's `LayeredTestReader`) until the ordered work order store-layered-store (S3) removes it
    /// and implements `parsed_file_counts` on `LayeredStore`.
    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        Ok(Vec::new())
    }
}
