//! `Store::failed_references_by_tail`: the failed references with some name tails, without their from-nodes.

use persistence_kit::StoragePredicate;

use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::unresolved_reference_from_row;

impl Store {
    /// The `unresolved_refs` rows with status `failed` whose `name_tail` is any of `tails` (any kind, any language),
    /// each with its `row_id`, whether or not its from-node is stored here: an overlay holds failed references whose
    /// from-node lives only in its base (a base reference parked through the layer is written into the overlay,
    /// `copy_parked_base_references`), so a merged read pairs them with the merged view's nodes itself. The tail a
    /// caller groups by is `crate::reference_tail::reference_name_tail(reference_name, Some(kind))`, what
    /// `park_references` wrote. Ordered by name tail, then row id. One query per `IN_CHUNK` distinct tails (the fork
    /// chunks by 500; there is no LIMIT, so the rows are the same); `text_in_chunks` sorts the tails before chunking,
    /// so concatenating the chunks keeps the order. No tails give no rows.
    pub(in crate::database) fn failed_references_by_tail(
        &self,
        tails: &[&str],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let order = ascending("unresolved_refs", &["name_tail", "id"]);
        let failed = text_eq("unresolved_refs", "status", "failed");
        let mut references = Vec::new();
        for named in text_in_chunks("unresolved_refs", "name_tail", tails) {
            let predicate = StoragePredicate::And(vec![named, failed.clone()]);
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
