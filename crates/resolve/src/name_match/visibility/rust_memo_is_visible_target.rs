//! `RustMemo::is_visible_target`: the driver's visibility check shares receiver evidence with matching.

use super::is_visible_target_with_rust::is_visible_target_with_rust;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustMemo;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

impl RustMemo {
    pub(crate) fn is_visible_target(
        &self,
        candidate: &Node,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> bool {
        if candidate.language != Language::Rust {
            return crate::name_match::is_visible_across_files(candidate, r, ctx);
        }
        is_visible_target_with_rust(candidate, r, ctx, self)
    }
}
