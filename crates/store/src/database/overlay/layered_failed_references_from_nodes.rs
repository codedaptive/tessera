//! `LayeredStore::layered_failed_references_from_nodes`: the failed references many nodes hold, over a stack.

use ::shared::{ReferenceKind, UnresolvedReference};

use super::encode::encode;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// The base's failed references of `kinds` held by `ids` that the overlay does not hide (row ids unchanged), and
    /// the overlay's, with layered row ids as `references_from` maps them; ordered as
    /// `Store::failed_references_from_nodes`, by from-node id, then row id. No ids or no kinds give no rows.
    pub(super) fn layered_failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut references: Vec<_> = self
            .base
            .failed_references_from_nodes(ids, kinds)?
            .into_iter()
            .filter(|reference| !shadow.hides_reference(reference))
            .collect();
        references.extend(self.overlay.failed_references_from_nodes(ids, kinds)?.into_iter().map(|mut reference| {
            reference.row_id = reference
                .row_id
                .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.depth, id)));
            reference
        }));
        references.sort_by(|a, b| (&a.from_node_id, a.row_id).cmp(&(&b.from_node_id, b.row_id)));
        Ok(references)
    }
}
