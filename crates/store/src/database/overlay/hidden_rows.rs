//! `HiddenRows`: the base rows an overlay hides and the overlay edges the base already holds, for the counts.

use std::collections::{HashMap, HashSet};

use ::shared::{Edge, EdgeKind, FileRecord, ReferenceKind, UnresolvedReference};

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, ReferenceKey};
use super::overlay_base::OverlayBase;

/// What a merged count subtracts from the base's and overlay's counts. Every row is read from the base through
/// `IndexRead`, so it is a row the base's own answer shows.
pub(in crate::database) struct HiddenRows {
    /// Base edges with a hidden endpoint or an overridden key, once each.
    pub(in crate::database) edges: Vec<Edge>,
    /// Base files at shadowed paths.
    pub(in crate::database) files: Vec<FileRecord>,
    /// Pending base references from hidden nodes or with an overridden key.
    pub(in crate::database) pending_references: usize,
    /// Overlay edges whose key a visible base edge holds: the stack answers those once, as the base's.
    pub(in crate::database) duplicate_edges: Vec<Edge>,
}

impl LayeredStore {
    /// The `HiddenRows` of `shadow` over this layer's base and overlay.
    pub(in crate::database) fn hidden_rows(&self, shadow: &ShadowedReads) -> Result<HiddenRows, StoreError> {
        let base = &*self.base;
        let ids: Vec<&str> = shadow.nodes().iter().map(|node| node.id.as_str()).collect();
        let mut edges: HashMap<EdgeKey, Edge> = HashMap::new();
        for edge in base.edges_out_of(&ids, &[])?.into_iter().chain(base.edges_into(&ids, &[])?) {
            edges.entry(EdgeKey::from(&edge)).or_insert(edge);
        }
        for key in shadow.edge_overrides() {
            if let Some(edge) = base.edges_out(&key.source, &[key.kind])?.into_iter().find(|e| EdgeKey::from(e) == *key) {
                edges.entry(key.clone()).or_insert(edge);
            }
        }
        let mut files = Vec::new();
        for path in shadow.paths() {
            files.extend(base.file_by_path(path)?);
        }
        Ok(HiddenRows {
            edges: edges.into_values().collect(),
            files,
            pending_references: pending_count(base, &hidden_references(base, shadow)?)?,
            duplicate_edges: self.duplicate_edges(shadow)?,
        })
    }

    /// The overlay's edges whose key a base edge `shadow` does not hide holds. Only the base edges out of the
    /// overlay edges' sources can share a key with them, so only those are read.
    fn duplicate_edges(&self, shadow: &ShadowedReads) -> Result<Vec<Edge>, StoreError> {
        let overlay = self.overlay.edges_of_kind(&[])?;
        let sources: HashSet<&str> = overlay.iter().map(|edge| edge.source.as_str()).collect();
        let sources: Vec<&str> = sources.into_iter().collect();
        let visible: HashSet<EdgeKey> = self
            .base
            .edges_out_of(&sources, &[])?
            .iter()
            .filter(|edge| !shadow.hides_edge(edge))
            .map(EdgeKey::from)
            .collect();
        Ok(overlay.into_iter().filter(|edge| visible.contains(&EdgeKey::from(edge))).collect())
    }
}

/// Every base reference `shadow` hides, once each (by row id).
fn hidden_references(base: &dyn OverlayBase, shadow: &ShadowedReads) -> Result<Vec<UnresolvedReference>, StoreError> {
    let every_kind: Vec<ReferenceKind> =
        EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind)).chain([ReferenceKind::FunctionRef]).collect();
    let mut found: HashMap<Option<i64>, UnresolvedReference> = HashMap::new();
    for node in shadow.nodes() {
        found.extend(base.references_from(&node.id, &every_kind)?.into_iter().map(|r| (r.row_id, r)));
    }
    for key in shadow.reference_overrides() {
        let rows = base.references_from(&key.from_node_id, &[key.reference_kind])?;
        found.extend(rows.into_iter().filter(|r| ReferenceKey::from(r) == *key).map(|r| (r.row_id, r)));
    }
    Ok(found.into_values().collect())
}

/// How many of `references` are pending: a reference is pending when the base's first pending row after the id just
/// below its own is itself.
fn pending_count(base: &dyn OverlayBase, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
    let mut pending = 0;
    for id in references.iter().filter_map(|reference| reference.row_id) {
        if base.pending_references_after(id - 1, 1, None)?.first().and_then(|r| r.row_id) == Some(id) {
            pending += 1;
        }
    }
    Ok(pending)
}
