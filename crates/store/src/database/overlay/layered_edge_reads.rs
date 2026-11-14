//! `EdgeReads for LayeredStore`: the edge lookups over a stack.

use std::cmp::Ordering;

use ::shared::{Edge, EdgeKind};

use super::layered_store::LayeredStore;
use super::merged_edges::merged_edges;
use crate::database::base::store_error::StoreError;
use crate::database::layered::EdgeReads;
use crate::row::ABSENT_COORDINATE;

/// Each read asks the base and the overlay the same question and merges the answers (`merged_edges`), after the pin
/// check (`shadowed_reads`). `edges_out` and `edges_in` order the merged rows as the single `Store` does; the batched
/// `edges_out_of` and `edges_into` order them by (endpoint, kind), which `Store` leaves unordered. Ties go base rows
/// first: the order a single index gives after a sync, which appends rewritten rows. `edges_of_kind` answers the
/// base's rows, then the overlay's.
impl EdgeReads for LayeredStore {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut edges = merged_edges(&shadow, self.base.edges_out(id, kinds)?, self.overlay.edges_out(id, kinds)?);
        edges.sort_by(|a, b| by_kind_then(a, b, &a.target, &b.target));
        Ok(edges)
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut edges = merged_edges(&shadow, self.base.edges_in(id, kinds)?, self.overlay.edges_in(id, kinds)?);
        edges.sort_by(|a, b| by_kind_then(a, b, &a.source, &b.source));
        Ok(edges)
    }

    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut edges =
            merged_edges(&shadow, self.base.edges_out_of(ids, kinds)?, self.overlay.edges_out_of(ids, kinds)?);
        edges.sort_by(|a, b| (&a.source, a.kind.as_str()).cmp(&(&b.source, b.kind.as_str())));
        Ok(edges)
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut edges =
            merged_edges(&shadow, self.base.edges_into(ids, kinds)?, self.overlay.edges_into(ids, kinds)?);
        edges.sort_by(|a, b| (&a.target, a.kind.as_str()).cmp(&(&b.target, b.kind.as_str())));
        Ok(edges)
    }

    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let shadow = self.shadowed_reads()?;
        Ok(merged_edges(&shadow, self.base.edges_of_kind(kinds)?, self.overlay.edges_of_kind(kinds)?))
    }
}

/// `edges_out`'s and `edges_in`'s order: kind, the other endpoint, line, column, as stored (kind as text, an absent
/// coordinate as `ABSENT_COORDINATE`).
fn by_kind_then(a: &Edge, b: &Edge, a_end: &str, b_end: &str) -> Ordering {
    let coordinate = |value: Option<u32>| value.map_or(ABSENT_COORDINATE, i64::from);
    (a.kind.as_str(), a_end, coordinate(a.line), coordinate(a.column))
        .cmp(&(b.kind.as_str(), b_end, coordinate(b.line), coordinate(b.column)))
}
