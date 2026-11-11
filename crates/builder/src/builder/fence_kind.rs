//! `FenceKind`: what a rebuild fence is for (4fdda779 fences.ts:39-43).

/// `Index`: a `codegraph index` rebuilds the root under the fence, and its jobs need the lease. `Release`: a
/// `codegraph uninit` deletes the root's index under it. Either fence refuses the root's hold opens and cold builds
/// (`RebuildFences::rebuild_held`, `is_fenced`); its sync and watch-sync jobs are still queued, and `drain` waits for
/// them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FenceKind {
    Index,
    Release,
}
