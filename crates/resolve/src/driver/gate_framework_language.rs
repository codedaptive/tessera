//! Only a registered framework's call answer may cross code-family boundaries.

use crate::resolve::context::ResolutionContext;
use crate::resolve::name_match::gate_language_match;
use crate::resolve::types::{ResolvedRef, UnresolvedRef};
use crate::shared::{EdgeKind, ReferenceKind};

pub(super) fn gate_framework_language(
    found: Option<ResolvedRef>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) {
        return found;
    }
    gate_language_match(found, r, ctx)
}
