//! `Store::pending_references_after`: the next batch of pending references.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::shared::UnresolvedReference;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::ascending::ascending;
use crate::store::database::query::query_mapped::query_mapped;
use crate::store::database::query::text_eq::text_eq;
use crate::store::row::unresolved_reference_from_row;

/// The reference kinds resolution settles before the others (the fork's `getUnresolvedReferencesBatchAfter`, #1577).
const PREREQUISITE_KINDS: [&str; 3] = ["imports", "extends", "implements"];

impl Store {
    /// At most `limit` pending references with a row id above `after`, in row id order, each with its `row_id`
    /// (the fork's keyset `getUnresolvedReferencesBatchAfter`; seeks `(status, id)`). `prerequisites`: `None` for
    /// every kind, `Some(true)` for imports, extends and implements only, `Some(false)` for every other kind.
    pub fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let mut terms = vec![
            text_eq("unresolved_refs", "status", "pending"),
            StoragePredicate::Gt(Column::new("unresolved_refs", "id"), TypedValue::Int(after)),
        ];
        if let Some(wanted) = prerequisites {
            let kinds = PREREQUISITE_KINDS
                .iter()
                .map(|k| TypedValue::Text(k.to_string()))
                .collect();
            let kind_in =
                StoragePredicate::In(Column::new("unresolved_refs", "reference_kind"), kinds);
            terms.push(if wanted {
                kind_in
            } else {
                StoragePredicate::Not(Box::new(kind_in))
            });
        }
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
