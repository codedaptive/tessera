//! `RebuildFences::is_removing` (4fdda779 fences.ts:111-118).

use std::path::Path;

use super::root_key::root_key;
use super::{FenceKind, RebuildFences};

impl RebuildFences {
    /// Whether `root` has a `Release` lease whose locks are not released yet (an ending one included): no job of
    /// the builder may open it. An `Index` lease, or none, is false.
    pub(crate) fn is_removing(&self, root: &Path) -> bool {
        self.leases.get(&root_key(root)).is_some_and(|lease| lease.kind == FenceKind::Release && !lease.released)
    }
}
