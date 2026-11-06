//! `StoreContext::new`.

use std::path::PathBuf;

use super::{MemoBounds, StoreContext};
use crate::store::Store;

impl<'a> StoreContext<'a> {
    /// A context over `store`, reading files under `root` (the project root the store's paths are relative to),
    /// with the default memo sizes (`MemoBounds::default()`, the fork's).
    pub fn new(store: &'a Store, root: impl Into<PathBuf>) -> Self {
        StoreContext::with_memo_bounds(store, root, MemoBounds::default())
    }
}
