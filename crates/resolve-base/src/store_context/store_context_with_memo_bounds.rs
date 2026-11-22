//! `StoreContext::with_memo_bounds`.

use std::path::PathBuf;
use std::sync::Mutex;

use super::context_memo::ContextMemo;
use super::{MemoBounds, StoreContext};
use ::store::Store;

impl<'a> StoreContext<'a> {
    /// A context over `store`, reading files under `root` (the project root the store's paths are relative to),
    /// its memos sized by `bounds` (`MemoBounds::none()` for none), at supertype generation 0.
    pub fn with_memo_bounds(store: &'a Store, root: impl Into<PathBuf>, bounds: MemoBounds) -> Self {
        StoreContext {
            store,
            root: root.into(),
            error: Default::default(),
            profile: Default::default(),
            memo: Mutex::new(ContextMemo::new(&bounds)),
            supertype_generation: Default::default(),
            in_method: Default::default(),
        }
    }
}
