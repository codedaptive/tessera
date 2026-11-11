//! `FenceKind`: what a rebuild fence is for (4fdda779 fences.ts:39-43).

/// `Index`: a `codegraph index` rebuilds the root under the fence, and its jobs need the lease. `Release`: a
/// `codegraph uninit` deletes the root's index under it, so no job of the builder may open the root meanwhile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FenceKind {
    Index,
    Release,
}
