//! `Store::failed_references_from_nodes`: the failed references many nodes hold, of some kinds.

use persistence_kit::StoragePredicate;

use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceReads;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::reference_kinds_in::reference_kinds_in;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::unresolved_reference_from_row;

impl Store {
    /// The `unresolved_refs` rows with status `failed` whose `from_node_id` is any of `ids` and whose kind is any of
    /// `kinds`, each with its `row_id`, ordered by node id, then row id (the fork's `externalConformances` fixes the
    /// kinds to implements and extends, store.ts:134; this method takes them as `kinds`). One query per `IN_CHUNK`
    /// distinct ids; `text_in_chunks` sorts the ids before chunking, so concatenating the chunks keeps that order. No
    /// ids or no kinds give no rows.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`ReferenceReads for LayeredStore`).
    pub fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceReads::failed_references_from_nodes(layer, ids, kinds);
        }
        let Some(kinds) = reference_kinds_in(kinds) else {
            return Ok(Vec::new());
        };
        let order = ascending("unresolved_refs", &["from_node_id", "id"]);
        let failed = text_eq("unresolved_refs", "status", "failed");
        let mut references = Vec::new();
        for sources in text_in_chunks("unresolved_refs", "from_node_id", ids) {
            let predicate = StoragePredicate::And(vec![sources, kinds.clone(), failed.clone()]);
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
