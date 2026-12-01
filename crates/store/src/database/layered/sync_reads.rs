//! `SyncReads`: the reads sync's engine makes that are not on `IndexRead`, read through a layer.

use ::shared::UnresolvedReference;

use crate::database::base::store_error::StoreError;

/// The reads a sync makes of the index beyond `IndexRead`: project metadata, the name set, the pending references of
/// the files it touched and the synthesis checks. Deliberately not part of `IndexRead`, so implementers of that
/// outside this crate (sync's fake index) are not broken by it, as with `SegmentVocabReads`. `Store` answers its own
/// tables; `LayeredStore` answers the stack's merged view. Each method answers as the `Store` method of the same
/// name. The resolution edge reads a sync's rebind makes are not here: their answer is edge row ids for a row-id
/// write, and they are inherent on `Store` (on the overlay write handle, layered row ids).
pub trait SyncReads {
    /// See `Store::metadata`.
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError>;
    /// See `Store::distinct_node_names`.
    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError>;
    /// See `Store::pending_references_in_files_after`.
    fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError>;
    /// See `Store::has_synthesized_edges_touching_file`.
    fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError>;
    /// See `Store::was_synthesis_input`.
    fn was_synthesis_input(&self, path: &str) -> Result<bool, StoreError>;
}
