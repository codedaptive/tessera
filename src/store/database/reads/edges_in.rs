//! `Store::edges_in`: the edges into one node.

use persistence_kit::StoragePredicate;

use crate::shared::{Edge, EdgeKind};
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::ascending::ascending;
use crate::store::database::query::kinds_in::kinds_in;
use crate::store::database::query::query_mapped::query_mapped;
use crate::store::database::query::text_eq::text_eq;
use crate::store::row::edge_from_row;

impl Store {
    /// The edges whose `target` is `id`, of any of `kinds` (every kind when empty), ordered by kind, source, line and
    /// column (the fork's `getIncomingEdges`). An absent line or column sorts first, as the fork's NULL does.
    pub fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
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
