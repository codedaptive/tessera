//! `StoreGraph::open`.

use std::path::Path;
use std::sync::Mutex;

use ::store::Store;
use ::store::StoreError;

use super::store_graph::StoreGraph;

impl StoreGraph {
    /// Open the index at `path` for reading (`Store::open_reader`: a missing file is `StoreError::NoIndex` and is
    /// not created; a file of another format version is `StoreError::SchemaVersion`; after that check, an overlay
    /// file is `StoreError::OverlayNeedsBase`, which carries its path).
    pub fn open(path: &Path) -> Result<StoreGraph, StoreError> {
        Ok(StoreGraph {
            store: Store::open_reader(path)?,
            error: Mutex::new(None),
        })
    }
}
