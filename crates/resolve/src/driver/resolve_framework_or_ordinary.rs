//! Frameworks precede imports and names; only an empty candidate set permits the Rust scoped retry.

use super::{
    higher_confidence::higher_confidence, is_chain_call::is_chain_call,
    is_unresolved_js_member_call::is_unresolved_js_member_call,
    match_rust_scoped_fallback::match_rust_scoped_fallback, ReferenceResolver,
};
use crate::name_match::gate_language_match;
use crate::name_match::match_reference;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    pub(super) fn resolve_framework_or_ordinary(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let framework = self.framework_candidates(r);
        if framework.finished {
            return framework.best;
        }
        // These script paths own the chain once reached, including their no-answer decisions.
        if is_unresolved_js_member_call(r) {
            return self.resolve_member_chain(r);
        }
        if is_chain_call(r) {
            return gate_language_match(
                match_reference(
                    r,
                    self.ctx,
                    &self.swift,
                    &self.rust,
                    &self.exact,
                    &self.go,
                    &self.type_imports,
                ),
                r,
                self.ctx,
            );
        }
        let imported = self.via_import(r);
        if imported
            .as_ref()
            .is_some_and(|found| found.confidence >= 0.9)
        {
            return imported;
        }
        higher_confidence(
            higher_confidence(framework.best, imported),
            self.visible_name_match(r),
        )
        .or_else(|| match_rust_scoped_fallback(r, self.ctx, &self.swift))
    }
}
