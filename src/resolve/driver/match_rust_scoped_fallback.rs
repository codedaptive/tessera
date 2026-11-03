//! `match_rust_scoped_fallback`: only a validated Rust factory chain can answer after ordinary candidates fail.

use crate::resolve::context::ResolutionContext;
use crate::resolve::name_match::{gate_language_match, match_scoped_call_chain};
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::types::{ResolvedRef, UnresolvedRef};
use crate::shared::{EdgeKind, Language, ReferenceKind};

/// The fork's scoped-chain deferred outcome on the prerequisite-ordered context. No ordinary name strategy or
/// import runs here: the returned method must belong to the factory's return type or one of its supertypes.
pub(crate) fn match_rust_scoped_fallback(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<ResolvedRef> {
    if r.language != Language::Rust || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    gate_language_match(match_scoped_call_chain(r, ctx, swift), r, ctx)
}
