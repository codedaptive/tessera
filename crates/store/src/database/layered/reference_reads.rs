//! `ReferenceReads`: unresolved references.

use ::shared::{ReferenceKind, UnresolvedReference};

use crate::database::base::store_error::StoreError;

/// The reference reads the resolver makes today: resolve-base's `StoreContext`
/// (crates/resolve-base/src/store_context/store_context_resolution.rs) and resolve's store driver
/// (crates/resolve/src/store_driver/resolve_store_references_with_progress.rs). On a single layer each method
/// answers as the `Store` method of the same name.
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
}
