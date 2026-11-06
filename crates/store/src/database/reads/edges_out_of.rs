//! `Store::edges_out_of`: the edges out of many nodes at once.

use persistence_kit::StoragePredicate;

use ::shared::Edge;
use ::shared::EdgeKind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::kinds_in::kinds_in;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::edge_from_row;

impl Store {
    /// The edges whose `source` is any of `ids`, of any of `kinds` (every kind when empty), in no particular order
    /// (the fork's `getOutgoingEdgesFrom`). One query per `IN_CHUNK` ids: the batched step a traversal takes per level.
    pub fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let mut edges = Vec::new();
        for endpoints in text_in_chunks("edges", "source", ids) {
            let predicate = match kinds_in("edges", kinds) {
                Some(kinds) => StoragePredicate::And(vec![endpoints, kinds]),
                None => endpoints,
            };
            let rows = self.rows();
            let rows = rows.as_ref();
            edges.extend(query_mapped(
                rows,
                "edges",
                Some(&predicate),
                &[],
                None,
                edge_from_row,
            )?);
        }
        Ok(edges)
    }
}
