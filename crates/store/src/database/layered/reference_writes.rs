//! `ReferenceWrites`: parking, deleting and requeueing unresolved references, and turning edges back into them.

use std::collections::BTreeSet;

use ::shared::{Language, UnresolvedReference};

use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, ReferenceKey};

/// The reference writes a writer makes, each naming its rows by key or by name. A rowid is never used to name a row
/// across layers, so `Store::delete_references_by_row_id`, `Store::park_references` and
/// `Store::replace_edges_with_references` stay inherent on `Store`, outside this trait, and the overlay write handle
/// (`LayeredStore::into_store`) refuses them (`StoreError::RowIdOnOverlay`). On a single layer each method answers as
/// the `Store` method of the same name.
pub trait ReferenceWrites {
    fn park_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError>;
    fn delete_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError>;
    fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, StoreError>;
    fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
    ) -> Result<(usize, BTreeSet<String>), StoreError>;
    fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError>;
    fn replace_edges_by_key_with_references(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError>;
}
