//! `StoreContext::with_memo_bounds`.

use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;

use super::context_memo::ContextMemo;
use super::{MemoBounds, StoreContext};
use crate::context::next_supertype_generation;
use ::store::Store;

impl<'a> StoreContext<'a> {
    /// A context over `store`, reading files under `root` (the project root the store's paths are relative to),
    /// its memos sized by `bounds` (`MemoBounds::none()` for none).
    pub fn with_memo_bounds(store: &'a Store, root: impl Into<PathBuf>, bounds: MemoBounds) -> Self {
        StoreContext {
            store,
            root: root.into(),
            error: Default::default(),
            profile: Default::default(),
            memo: Mutex::new(ContextMemo::new(&bounds)),
            supertype_generation: AtomicU64::new(next_supertype_generation()),
        }
    }
}
