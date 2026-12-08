//! `IndexedProject::layer_ids`: the ids of the nodes an overlay's layers hold over the bottom index of its stack.

use std::collections::HashMap;
use std::sync::{Arc, PoisonError};

use ::store::Store;
use ::store::StoreError;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// The ids of the merged view's nodes in every path the layers hold over the bottom index: a path whose merged
    /// file record's content hash differs from the bottom index's, or that the bottom index lacks. A path a layer
    /// deletes needs none, since the merged reads already hide its rows below. Empty on a plain index. Cached on the
    /// merged store's revision, so it is read again only after the overlay moves.
    ///
    /// A store error comes back as its text: on a layer whose pin no longer matches the layer below, the
    /// `StoreError::StaleLayer` that asks to rebuild the overlay.
    pub(crate) fn layer_ids(&self) -> Result<Arc<Vec<String>>, String> {
        let Some(base) = self.base.as_ref() else {
            return Ok(Arc::default());
        };
        let merged = self.graph.store();
        let revision = merged.revision().map_err(|e| e.to_string())?;
        let mut slot = self
            .layer_ids
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some((cached, ids)) = slot.as_ref() {
            if *cached == revision {
                return Ok(Arc::clone(ids));
            }
        }
        let ids = Arc::new(read_layer_ids(merged, base).map_err(|e| e.to_string())?);
        *slot = Some((revision, Arc::clone(&ids)));
        Ok(ids)
    }
}

/// The ids of `merged`'s nodes in the paths whose hash differs from `base`'s or that `base` lacks.
fn read_layer_ids(merged: &Store, base: &Store) -> Result<Vec<String>, StoreError> {
    let base_hashes: HashMap<String, String> = base.file_hashes()?.into_iter().collect();
    let mut ids = Vec::new();
    for (path, hash) in merged.file_hashes()? {
        if base_hashes.get(&path) == Some(&hash) {
            continue;
        }
        ids.extend(merged.nodes_by_file(&path)?.into_iter().map(|node| node.id));
    }
    Ok(ids)
}
