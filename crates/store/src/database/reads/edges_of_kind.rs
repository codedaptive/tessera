//! `Store::edges_of_kind`: the edges of some kinds across the whole graph.

use ::shared::Edge;
use ::shared::EdgeKind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::EdgeReads;
use crate::database::query::ascending::ascending;
use crate::database::query::kinds_in::kinds_in;
use crate::database::query::query_mapped::query_mapped;
use crate::row::edge_from_row;

impl Store {
    /// The edges of any of `kinds` (every kind when empty), in row (`edges.id`) order: the whole-graph scan the
    /// fork's suspects query makes, which sets no order.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`EdgeReads
    /// for LayeredStore`).
    pub fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return EdgeReads::edges_of_kind(layer, kinds);
        }
        query_mapped(
            self.rows().as_ref(),
            "edges",
            kinds_in("edges", kinds).as_ref(),
            &ascending("edges", &["id"]),
            None,
            edge_from_row,
        )
    }
}
