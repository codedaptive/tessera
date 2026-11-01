//! `Store::edges_in`: the edges into one node.

use persistence_kit::StoragePredicate;

use super::ascending::ascending;
use super::kinds_in::kinds_in;
use super::query_mapped::query_mapped;
use super::store::Store;
use super::store_error::StoreError;
use super::text_eq::text_eq;
use crate::shared::{Edge, EdgeKind};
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
