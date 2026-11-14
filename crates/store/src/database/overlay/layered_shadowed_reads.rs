//! `LayeredStore::shadowed_reads`: check the pin, then gather (or reuse) what the overlay hides in its base.

use std::collections::HashSet;
use std::sync::Arc;

use super::in_place_references::in_place_references;
use super::layered_store::LayeredStore;
use super::shadowed_paths::shadowed_paths;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::database::query::query_mapped::query_mapped;
use crate::row::{edge_from_row, unresolved_reference_from_row};

impl LayeredStore {
    /// `StoreError::StaleLayer` when the overlay is not pinned to the base's current content revision
    /// (`require_current_pin`); otherwise the `ShadowedReads` of the overlay as it is now. Every merged read starts
    /// here. The set is cached under (pin, overlay content revision): every table it reads is a content table, so an
    /// overlay write moves the key, as does a re-pin; and while the pin matches, the base has not moved either. The
    /// hidden nodes are read from the base through `IndexRead` (`nodes_by_file` of each shadowed path), so over a
    /// base that is itself an overlay they are the nodes its merged view answers.
    pub(in crate::database) fn shadowed_reads(&self) -> Result<Arc<ShadowedReads>, StoreError> {
        self.require_current_pin()?;
        let key = (self.base_pin()?, self.overlay.content_revision()?);
        let mut cache = self.shadow_cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((cached, shadow)) = &*cache {
            if *cached == key {
                return Ok(Arc::clone(shadow));
            }
        }
        let shadow = Arc::new(self.unpinned_shadow()?);
        *cache = Some((key, Arc::clone(&shadow)));
        Ok(shadow)
    }

    /// The `ShadowedReads` of the overlay as it is now, with the overlay references that answer in place of base rows
    /// (`in_place_references`), built afresh with no pin check and no cache: what a write on
    /// a layer whose pin is stale reads, since writes never check the pin (`LayeredStore::write_shadow`).
    pub(in crate::database) fn unpinned_shadow(&self) -> Result<ShadowedReads, StoreError> {
        let paths = shadowed_paths(&self.overlay)?;
        let mut nodes = Vec::new();
        for path in &paths {
            nodes.extend(self.base.nodes_by_file(path)?);
        }
        let shadow = ShadowedReads::new(paths, nodes, self.edge_overrides()?, self.reference_overrides()?);
        let in_place = in_place_references(&self.overlay, &*self.base, &shadow)?;
        Ok(shadow.with_in_place(in_place))
    }

    /// The keys of the overlay's `edge_overrides`. Its columns are the `edges` key columns, so a row reads as an
    /// `Edge` with no metadata or provenance.
    fn edge_overrides(&self) -> Result<HashSet<EdgeKey>, StoreError> {
        let rows = query_mapped(self.overlay.rows().as_ref(), "edge_overrides", None, &[], None, edge_from_row)?;
        Ok(rows.iter().map(EdgeKey::from).collect())
    }

    /// The keys of the overlay's `reference_overrides`, read as `unresolved_refs` key columns.
    fn reference_overrides(&self) -> Result<HashSet<ReferenceKey>, StoreError> {
        let rows = query_mapped(
            self.overlay.rows().as_ref(),
            "reference_overrides",
            None,
            &[],
            None,
            unresolved_reference_from_row,
        )?;
        Ok(rows.iter().map(ReferenceKey::from).collect())
    }
}
