//! `ReferenceResolver::match_name`: the name-matching strategy, Swift's type calls first.

use super::ReferenceResolver;
use crate::resolve::name_match::{gate_language_match, match_reference};
use crate::resolve::swift::labels::{retarget_swift_overload, swift_call_fits_labels};
use crate::resolve::swift::type_visibility::{
    is_swift_type_call, is_swift_type_path_call, resolve_swift_type_call,
    resolve_swift_type_path_call,
};
use crate::resolve::types::{ResolvedRef, UnresolvedRef};
use crate::shared::{EdgeKind, Language, Node, ReferenceKind};

impl ReferenceResolver<'_> {
    /// The name match (the fork's `matchReference`). A Swift call through a type path, or a static call on a project
    /// type, is that type's member or nothing (`resolve_swift_type_path_call`, `resolve_swift_type_call`, whose
    /// overloads the call's argument labels pick); every other reference, and a type call on no project type, goes to
    /// `match_reference`. The answer passes the language gate, and a Swift call's then moves to the overload its argument
    /// labels fit (`retarget_swift_overload`).
    pub(super) fn match_name(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        self.match_name_inner(r)
            .map(|found| retarget_swift_overload(found, r, self.ctx))
    }

    /// The strategies of `match_name`, before a Swift call moves to the overload its labels fit.
    fn match_name_inner(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let swift_call = r.language == Language::Swift
            && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls);
        if swift_call && is_swift_type_path_call(&r.reference_name) {
            let found = resolve_swift_type_path_call(r, self.ctx, &self.swift);
            return gate_language_match(found, r, self.ctx);
        }
        if swift_call && is_swift_type_call(&r.reference_name) {
            let fits = |decl: &Node| swift_call_fits_labels(r, decl, self.ctx);
            if let Some(typed) = resolve_swift_type_call(r, self.ctx, &self.swift, &fits) {
                return gate_language_match(typed, r, self.ctx);
            }
        }
        match_reference(r, self.ctx, &self.swift, &self.rust)
    }
}
