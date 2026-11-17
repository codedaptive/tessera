//! `RustMemo::is_visible_target`: the driver's visibility check shares receiver evidence with matching.

use super::is_visible_target_with_rust::is_visible_target_with_rust;
use ::resolve_base::context::ResolutionContext;
use crate::driver::go::GoMemo;
use crate::rust::RustMemo;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

impl RustMemo {
    /// The driver's visibility check, reading this run's Rust marks and Go package memo.
    pub(crate) fn is_visible_target(
        &self,
        candidate: &Node,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        go: &GoMemo,
    ) -> bool {
        is_visible_target_with_rust(candidate, r, ctx, self, go)
    }
}
