//! `ReferenceReads`: unresolved references.

use ::shared::{Node, ReferenceKind, UnresolvedReference};

use crate::database::base::store_error::StoreError;

/// The reference reads the resolver makes today: resolve-base's `StoreContext`
/// (crates/resolve-base/src/store_context/store_context_resolution.rs) and resolve's store driver
/// (crates/resolve/src/store_driver/resolve_store_references_with_progress.rs). The two failed-reference reads are
/// for tool-orphans, which does not call them yet. On a single layer each method answers as the `Store` method of
/// the same name.
pub trait ReferenceReads {
    fn references_from(
        &self,
        node_id: &str,
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError>;
    fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError>;
    /// The failed references whose name tail is any of `tails`, each paired with its stored from-node; `Store`
    /// answers as `Store::failed_references_named`. The empty default is S-102's add step, kept only by test fakes
    /// (sync's `LayeredTestReader` in crates/index). The ordered work order store-layered-store (R-24 step 3, S3)
    /// removes it and implements `failed_references_named` on `LayeredStore`.
    fn failed_references_named(
        &self,
        _tails: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        Ok(Vec::new())
    }
    /// The failed references of any of `kinds` held by any of `ids`; `Store` answers as
    /// `Store::failed_references_from_nodes`. The empty default is S-102's add step, kept only by test fakes
    /// (sync's `LayeredTestReader` in crates/index). The ordered work order store-layered-store (R-24 step 3, S3)
    /// removes it and implements `failed_references_from_nodes` on `LayeredStore`.
    fn failed_references_from_nodes(
        &self,
        _ids: &[&str],
        _kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        Ok(Vec::new())
    }
}
