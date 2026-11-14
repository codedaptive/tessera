//! `ReferenceReads for LayeredStore`: the unresolved references over a stack.

use ::shared::{ReferenceKind, UnresolvedReference};

use super::layered_page::layered_page;
use super::layered_row_id::encode;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceReads;

/// Each read runs the pin check (`shadowed_reads`) and drops the base references the overlay hides (from a hidden
/// node, or with an overridden key). Row ids are layered (`layered_row_id`): a base row's id unchanged, an overlay
/// row's `(depth << 40) | rowid`, so ids ascend base rows first and `pending_references_after` pages across both.
impl ReferenceReads for LayeredStore {
    fn references_from(
        &self,
        node_id: &str,
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut references: Vec<_> = self
            .base
            .references_from(node_id, kinds)?
            .into_iter()
            .filter(|reference| !shadow.hides_reference(reference))
            .collect();
        references.extend(self.overlay.references_from(node_id, kinds)?.into_iter().map(|mut reference| {
            reference.row_id = reference.row_id.map(|id| encode(self.depth, id));
            reference
        }));
        // `Store::references_from` orders by (reference_name, id); base ids are below overlay ids.
        references.sort_by(|a, b| a.reference_name.cmp(&b.reference_name));
        Ok(references)
    }

    fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        layered_page(
            self.depth,
            after,
            limit,
            |after, limit| self.base.pending_references_after(after, limit, prerequisites),
            |after, limit| self.overlay.pending_references_after(after, limit, prerequisites),
            |reference: &UnresolvedReference| shadow.hides_reference(reference),
        )
    }
}
