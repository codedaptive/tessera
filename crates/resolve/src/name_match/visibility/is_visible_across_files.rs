//! `is_visible_across_files`: visibility for callers without a resolver's Rust and Go memos.

use super::is_visible_target_with_rust::is_visible_target_with_rust;
use ::resolve_base::context::ResolutionContext;
use crate::driver::go::GoMemo;
use crate::rust::RustMemo;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

/// Rejects a name match's settled target rather than promoting another candidate (fork `isVisibleAcrossFiles`).
/// The driver's `RustMemo::is_visible_target` supplies typed-receiver evidence and its Go package memo; fuzzy
/// callers use this signature, with empty memos that read Go package clauses afresh on each call.
pub(crate) fn is_visible_across_files(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    is_visible_target_with_rust(candidate, r, ctx, &RustMemo::default(), &GoMemo::default())
}
