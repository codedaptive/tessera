//! `Store::references_from_nodes`: the references many nodes hold, of some kinds.

use persistence_kit::StoragePredicate;

use super::ascending::ascending;
use super::query_mapped::query_mapped;
use super::reference_kinds_in::reference_kinds_in;
use super::store::Store;
use super::store_error::StoreError;
use super::text_in_chunks::text_in_chunks;
use crate::shared::{ReferenceKind, UnresolvedReference};
use crate::store::row::unresolved_reference_from_row;

impl Store {
    /// `references_from` for each of `ids` at once: the `unresolved_refs` rows whose `from_node_id` is any of `ids`
    /// and whose kind is any of `kinds`, pending and failed alike, each with its `row_id`, ordered by node id,
    /// reference name, then row id. One query per `IN_CHUNK` distinct ids; `text_in_chunks` sorts the ids before
    /// chunking, so concatenating the chunks keeps that order. No ids or no kinds give no rows.
    pub fn references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let Some(kinds) = reference_kinds_in(kinds) else {
            return Ok(Vec::new());
        };
        let order = ascending("unresolved_refs", &["from_node_id", "reference_name", "id"]);
        let mut references = Vec::new();
        for sources in text_in_chunks("unresolved_refs", "from_node_id", ids) {
            let predicate = StoragePredicate::And(vec![sources, kinds.clone()]);
            references.extend(query_mapped(
                self.rows().as_ref(),
                "unresolved_refs",
                Some(&predicate),
                &order,
                None,
                unresolved_reference_from_row,
            )?);
        }
        Ok(references)
    }
}
