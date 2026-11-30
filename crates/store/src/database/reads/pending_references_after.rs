//! `Store::pending_references_after`: the next batch of pending references.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::prerequisite_kinds_term::prerequisite_kinds_term;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::layered::ReferenceReads;
use crate::row::unresolved_reference_from_row;

impl Store {
    /// At most `limit` pending references with a row id above `after`, in row id order, each with its `row_id`
    /// (the fork's keyset `getUnresolvedReferencesBatchAfter`; seeks the partial `idx_unresolved_pending_id`, which
    /// holds pending rows only). `prerequisites`: `None` for
    /// every kind, `Some(true)` for imports, extends and implements only, `Some(false)` for every other kind.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`ReferenceReads for LayeredStore`).
    pub fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceReads::pending_references_after(layer, after, limit, prerequisites);
        }
        let mut terms = vec![
            text_eq("unresolved_refs", "status", "pending"),
            StoragePredicate::Gt(Column::new("unresolved_refs", "id"), TypedValue::Int(after)),
        ];
        terms.extend(prerequisite_kinds_term(prerequisites));
        let predicate = StoragePredicate::And(terms);
        let order = ascending("unresolved_refs", &["id"]);
        let rows = self.rows();
        let rows = rows.as_ref();
        query_mapped(
            rows,
            "unresolved_refs",
            Some(&predicate),
            &order,
            Some(limit),
            unresolved_reference_from_row,
        )
    }
}
