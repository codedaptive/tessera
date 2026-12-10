//! `ReferenceReads`: unresolved references.

use ::shared::{Node, ReferenceKind, UnresolvedReference};

use crate::database::base::store_error::StoreError;

/// The reference reads the resolver makes today: resolve-base's `StoreContext`
/// (crates/resolve-base/src/store_context/store_context_resolution.rs) and resolve's store driver
/// (crates/resolve/src/store_driver/resolve_store_references_with_progress.rs). The two failed-reference reads have
/// two readers. Tool-orphans' `OrphansStoreOver` (crates/tool-orphans/src/store) calls both: `failed_references_named`
/// through `failed_refs_over`, and `failed_references_from_nodes` in `external_conformances`. Tool-support's
/// `unlinked_reference_sites` (crates/tool-support/src/handlers/symbols/unlinked_reference_sites.rs) calls
/// `failed_references_named` and the inherent `Store::failed_references_with_full_name`. On a single layer each method answers as the `Store` method of the same name; on a
/// `LayeredStore` it answers the merged view in the same order, save the limit
/// `LayeredStore::layered_failed_references_named` names.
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
    /// answers as `Store::failed_references_named`.
    fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError>;
    /// The failed references of any of `kinds` held by any of `ids`; `Store` answers as
    /// `Store::failed_references_from_nodes`.
    fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError>;
}
