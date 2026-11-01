//! `StoreContext::new`.

use std::path::PathBuf;

use super::StoreContext;
use crate::store::Store;

impl<'a> StoreContext<'a> {
    /// A context over `store`, reading files under `root` (the project root the store's paths are relative to).
    pub fn new(store: &'a Store, root: impl Into<PathBuf>) -> Self {
        StoreContext {
            store,
            root: root.into(),
            error: Default::default(),
        }
    }
}
