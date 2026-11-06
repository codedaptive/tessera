//! `is_visible_across_files`: visibility for callers without a resolver's Rust memo.

use super::is_visible_target_with_rust::is_visible_target_with_rust;
use crate::resolve::context::ResolutionContext;
use crate::resolve::rust::RustMemo;
use crate::resolve::types::UnresolvedRef;
use crate::shared::Node;

/// Rejects a name match's settled target rather than promoting another candidate (fork `isVisibleAcrossFiles`).
/// The driver's `RustMemo::is_visible_target` supplies typed-receiver evidence; fuzzy callers use this signature.
pub(crate) fn is_visible_across_files(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    is_visible_target_with_rust(candidate, r, ctx, &RustMemo::default())
}
