//! `Store::failed_references_by_full_name`: the failed references with some full names, without their from-nodes.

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
    /// The `unresolved_refs` rows with status `failed` whose `reference_name` is exactly any of `names` (any kind, any
    /// language), each with its `row_id`, whether or not its from-node is stored here: an overlay holds failed
    /// references whose from-node lives only in its base, so a merged read pairs them with the merged view's nodes
    /// itself. Ordered by reference name, then row id. One query per `IN_CHUNK` distinct names; `text_in_chunks`
    /// sorts and deduplicates the names before chunking, so concatenating the chunks keeps the order and a repeated
    /// name gives its rows once. No names give no rows.
    pub(in crate::database) fn failed_references_by_full_name(
        &self,
        names: &[&str],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let order = ascending("unresolved_refs", &["reference_name", "id"]);
        let failed = text_eq("unresolved_refs", "status", "failed");
        let mut references = Vec::new();
        for named in text_in_chunks("unresolved_refs", "reference_name", names) {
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
