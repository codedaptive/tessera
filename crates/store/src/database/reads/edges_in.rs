//! `Store::edges_in`: the edges into one node.

use persistence_kit::StoragePredicate;

use ::shared::Edge;
use ::shared::EdgeKind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::kinds_in::kinds_in;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::layered::EdgeReads;
use crate::row::edge_from_row;

impl Store {
    /// The edges whose `target` is `id`, of any of `kinds` (every kind when empty), ordered by kind, source, line and
    /// column (the fork's `getIncomingEdges`). An absent line or column sorts first, as the fork's NULL does.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`EdgeReads for LayeredStore`).
    pub fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return EdgeReads::edges_in(layer, id, kinds);
        }
        let endpoint = text_eq("edges", "target", id);
        let predicate = match kinds_in("edges", kinds) {
            Some(kinds) => StoragePredicate::And(vec![endpoint, kinds]),
            None => endpoint,
        };
        let order = ascending("edges", &["kind", "source", "line", "col"]);
        query_mapped(
            self.rows().as_ref(),
            "edges",
            Some(&predicate),
            &order,
            None,
            edge_from_row,
        )
    }
}
