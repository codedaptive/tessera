//! `Store::references_from`: the references one node holds, of some kinds.

use persistence_kit::StoragePredicate;

use crate::shared::{ReferenceKind, UnresolvedReference};
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::ascending::ascending;
use crate::store::database::query::query_mapped::query_mapped;
use crate::store::database::query::reference_kinds_in::reference_kinds_in;
use crate::store::database::query::text_eq::text_eq;
use crate::store::row::unresolved_reference_from_row;

impl Store {
    /// The `unresolved_refs` rows whose `from_node_id` is `node_id` and whose kind is any of `kinds`, pending and
    /// failed alike, each with its `row_id`, ordered by reference name, then row id (the per-node read resolve uses
    /// in place of the fork's name-keyed `getUnresolvedReferenceSourcesNamed`; seeks `idx_unresolved_from_name`). No
    /// kinds give no rows.
    pub fn references_from(
        &self,
        node_id: &str,
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let Some(kinds) = reference_kinds_in(kinds) else {
            return Ok(Vec::new());
        };
        let predicate = StoragePredicate::And(vec![
            text_eq("unresolved_refs", "from_node_id", node_id),
            kinds,
        ]);
        let order = ascending("unresolved_refs", &["reference_name", "id"]);
        query_mapped(
            self.rows().as_ref(),
            "unresolved_refs",
            Some(&predicate),
            &order,
            None,
            unresolved_reference_from_row,
        )
    }
}
