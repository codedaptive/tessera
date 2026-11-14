//! `ReferenceReads for Store`: the reference reads on a single layer.

use ::shared::{Node, ReferenceKind, UnresolvedReference};

use super::reference_reads::ReferenceReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

/// Each method calls the inherent method of the same name.
impl ReferenceReads for Store {
    fn references_from(
        &self,
        node_id: &str,
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        Store::references_from(self, node_id, kinds)
    }

    fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        Store::pending_references_after(self, after, limit, prerequisites)
    }

    fn failed_references_named(
        &self,
        tails: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        Store::failed_references_named(self, tails)
    }

    fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        Store::failed_references_from_nodes(self, ids, kinds)
    }
}
