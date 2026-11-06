//! `RustMemo::is_visible_target`: the driver's visibility check shares receiver evidence with matching.

use super::is_visible_target_with_rust::is_visible_target_with_rust;
use crate::resolve::{context::ResolutionContext, rust::RustMemo, types::UnresolvedRef};
use crate::shared::{Language, Node};

impl RustMemo {
    pub(crate) fn is_visible_target(
        &self,
        candidate: &Node,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> bool {
        if candidate.language != Language::Rust {
            return crate::resolve::name_match::is_visible_across_files(candidate, r, ctx);
        }
        is_visible_target_with_rust(candidate, r, ctx, self)
    }
}
