//! `Store::edges_out_of`: the edges out of many nodes at once.

use persistence_kit::StoragePredicate;

use ::shared::Edge;
use ::shared::EdgeKind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::EdgeReads;
use crate::database::query::ascending::ascending;
use crate::database::query::kinds_in::kinds_in;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::edge_from_row;

impl Store {
    /// The edges whose `source` is any of `ids`, of any of `kinds` (every kind when empty), ordered by source id,
    /// then kind, then `edges.id` (insertion order), text compared byte-wise (the fork's `getOutgoingEdgesFrom`).
    /// The fork's query has no `ORDER BY` and walks its `(source, kind)` index in this order; here the plan seeks
    /// the unique constraint's index on `source` and the `ORDER BY` sets the order. One query per `IN_CHUNK` ids:
    /// the batched step a traversal takes per level; `text_in_chunks` sorts and dedups the ids byte-wise before
    /// chunking, so the chunks' results concatenated keep the order.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`EdgeReads
    /// for LayeredStore`).
    pub fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return EdgeReads::edges_out_of(layer, ids, kinds);
        }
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
                &ascending("edges", &["source", "kind", "id"]),
                None,
                edge_from_row,
            )?);
        }
        Ok(edges)
    }
}
