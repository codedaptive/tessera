//! `ReferenceReads for LayeredStore`: the unresolved references over a stack.

use ::shared::{Node, ReferenceKind, UnresolvedReference};

use super::layered_page::layered_page;
use super::encode::encode;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceReads;

/// Each read runs the pin check (`shadowed_reads`) and drops the base references the overlay hides (from a hidden
/// node, or with an overridden key). Row ids are layered (`encode`): a base row's id unchanged, an overlay
/// row's `(depth << 40) | rowid`, so ids ascend base rows first and `pending_references_after` pages across both. An
/// overlay row that replaces an overridden base row in place (`ShadowedReads::in_place`: a park or requeue a single
/// index makes in place) answers with that base row's id, at its position, and only there. The two failed-reference
/// reads delegate to `layered_failed_references_named` and `layered_failed_references_from_nodes`.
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
            reference.row_id = reference
                .row_id
                .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.depth, id)));
            reference
        }));
        // `Store::references_from` orders by (reference_name, id).
        references.sort_by(|a, b| (&a.reference_name, a.row_id).cmp(&(&b.reference_name, b.row_id)));
        Ok(references)
    }

    fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let in_place = self.pending_in_place(&shadow, prerequisites)?;
        layered_page(
            self.depth,
            after,
            limit,
            |after, limit| {
                let (mut page, scanned) = self.visible_base_pending(&shadow, after, limit, prerequisites)?;
                let reached = |id: i64| scanned.map_or(true, |last| id <= last);
                page.extend(in_place.iter().filter(|r| r.row_id.is_some_and(|id| id > after && reached(id))).cloned());
                page.sort_by_key(|reference| reference.row_id);
                page.truncate(limit);
                Ok(page)
            },
            |after, limit| self.own_pending(&shadow, after, limit, prerequisites),
            |_| false,
        )
    }

    fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        self.layered_failed_references_named(tails)
    }

    fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_failed_references_from_nodes(ids, kinds)
    }
}

impl LayeredStore {
    /// At least `limit` pending base references above `after` that `shadow` does not hide, fewer only when the base
    /// runs out, paged through hidden ones; with the last base id read, or `None` when the base ran out.
    fn visible_base_pending(
        &self,
        shadow: &ShadowedReads,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<(Vec<UnresolvedReference>, Option<i64>), StoreError> {
        let mut visible = Vec::new();
        let mut cursor = after;
        while visible.len() < limit {
            let page = self.base.pending_references_after(cursor, limit, prerequisites)?;
            let Some(last) = page.last().and_then(|reference| reference.row_id) else { return Ok((visible, None)) };
            cursor = last;
            let exhausted = page.len() < limit;
            visible.extend(page.into_iter().filter(|reference| !shadow.hides_reference(reference)));
            if exhausted {
                return Ok((visible, None));
            }
        }
        Ok((visible, Some(cursor)))
    }

    /// At most `limit` of the overlay's own pending references above its row id `after` that do not answer in place
    /// of a base row, with their overlay row ids, paged through the in-place ones.
    fn own_pending(
        &self,
        shadow: &ShadowedReads,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let mut own = Vec::new();
        let mut cursor = after;
        while own.len() < limit {
            let page = self.overlay.pending_references_after(cursor, limit, prerequisites)?;
            let Some(last) = page.last().and_then(|reference| reference.row_id) else { break };
            cursor = last;
            let exhausted = page.len() < limit;
            own.extend(page.into_iter().filter(|r| !r.row_id.is_some_and(|id| shadow.in_place.contains_key(&id))));
            if exhausted {
                break;
            }
        }
        own.truncate(limit);
        Ok(own)
    }
}
