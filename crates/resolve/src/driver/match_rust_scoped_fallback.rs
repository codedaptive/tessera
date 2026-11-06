//! `match_rust_scoped_fallback`: only a validated Rust factory chain can answer after ordinary candidates fail.

use ::resolve_base::context::ResolutionContext;
use crate::name_match::gate_language_match;
use crate::name_match::match_scoped_call_chain;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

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
