//! A VB.NET read through a type's name (`Win32.SWP_NOSIZE`) goes first; then frameworks precede imports and names;
//! a COBOL copybook member stops before the name match; only an empty candidate set permits the Rust scoped retry.

use super::{
    higher_confidence::higher_confidence, is_chain_call::is_chain_call,
    is_unresolved_js_member_call::is_unresolved_js_member_call,
    match_rust_scoped_fallback::match_rust_scoped_fallback, ReferenceResolver,
};
use ::resolve_base::import_resolver::is_cobol_copybook_ref;
use crate::name_match::gate_language_match;
use crate::name_match::match_reference;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

impl ReferenceResolver<'_> {
    pub(super) fn resolve_framework_or_ordinary(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if r.language == Language::Vbnet {
            if let Some(read) = crate::vbnet::match_vb_type_member_read(r, self.ctx) {
                return gate_language_match(Some(read), r, self.ctx);
            }
        }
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
        // A copybook member is its file or nothing: a name match would link `COPY PAUTBPCB.` to a same-named data
        // item (fork index.ts:2059-2078).
        if is_cobol_copybook_ref(r) {
            return higher_confidence(framework.best, imported);
        }
        higher_confidence(
            higher_confidence(framework.best, imported),
            self.visible_name_match(r),
        )
        .or_else(|| match_rust_scoped_fallback(r, self.ctx, &self.swift))
    }
}
