//! `ReferenceResolver::resolve_one`: resolve one reference.

use super::has_any_possible_match::has_any_possible_match;
use super::is_chain_call::is_chain_call;
use super::is_unresolved_js_member_call::is_unresolved_js_member_call;
use super::resolve_function_ref::resolve_function_ref;
use super::ReferenceResolver;
use crate::resolve::name_match::{gate_language_match, match_reference};
use crate::resolve::type_parameters::gate_type_parameter;
use crate::resolve::types::{ResolvedRef, UnresolvedRef};
use crate::shared::{Language, NodeKind, ReferenceKind};

/// The higher confidence wins; the first of two equal ones stays (the fork's `reduce`).
fn higher(best: Option<ResolvedRef>, next: Option<ResolvedRef>) -> Option<ResolvedRef> {
    match (best, next) {
        (Some(a), Some(b)) => Some(if b.confidence > a.confidence { b } else { a }),
        (a, b) => a.or(b),
    }
}

impl ReferenceResolver<'_> {
    /// The import strategy's answer, passed through the language gate.
    fn via_import(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let found = self.imports?.resolve_via_import(r, self.ctx);
        gate_language_match(found, r, self.ctx)
    }

    /// A `function_ref` takes the import answer when it targets a function or method (a class too in Python), else
    /// the function-ref matcher's.
    fn resolve_function_value(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if let Some(imported) = self.via_import(r) {
            let kind = self
                .ctx
                .get_node_by_id(&imported.target_node_id)
                .map(|n| n.kind);
            let fits = matches!(kind, Some(NodeKind::Function | NodeKind::Method))
                || (r.language == Language::Python && kind == Some(NodeKind::Class));
            if fits {
                return Some(imported);
            }
        }
        gate_language_match(resolve_function_ref(r, self.ctx), r, self.ctx)
    }

    /// `a.b.c()` in script: through the import only when `a` is a namespace import and the target is a callable or a
    /// value; otherwise nothing (the fork's `matchObjectPathCall`, an object literal hung on a path, is a later feature,
    /// so neither the import nor a name match may link the root).
    fn resolve_member_chain(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let root = r.reference_name.split('.').next()?;
        if !self.imports?.binds_namespace(r, root, self.ctx) {
            return None;
        }
        let imported = self.via_import(r)?;
        let kind = self.ctx.get_node_by_id(&imported.target_node_id)?.kind;
        let linkable = matches!(
            kind,
            NodeKind::Function
                | NodeKind::Method
                | NodeKind::Class
                | NodeKind::Constant
                | NodeKind::Variable
        );
        linkable.then_some(imported)
    }

    /// Resolves one reference (the fork's `resolveOneIn`): the strategies' answer, then the gates every answer obeys.
    /// A name an enclosing declaration declares as a type parameter is that parameter, never a symbol elsewhere
    /// (see `type_parameters`).
    pub fn resolve_one(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        gate_type_parameter(
            self.resolve_one_inner(r),
            r,
            self.ctx,
            &self.type_parameters,
        )
    }

    /// The strategies (the spine of the fork's `resolveOneInner`). A name nothing carries is dropped unless the
    /// import strategy admits it. A `function_ref` has its own path. Otherwise the import answer (returned at once
    /// from 0.9) and the name match compete, the higher confidence winning.
    fn resolve_one_inner(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let admitted = self.imports.is_some_and(|i| i.admits(r, self.ctx));
        if !admitted && !has_any_possible_match(&r.reference_name, self.ctx) {
            return None;
        }
        if r.reference_kind == ReferenceKind::FunctionRef {
            return self.resolve_function_value(r);
        }
        if is_unresolved_js_member_call(r) {
            return self.resolve_member_chain(r);
        }
        if is_chain_call(r) {
            return gate_language_match(match_reference(r, self.ctx), r, self.ctx);
        }
        let imported = self.via_import(r);
        if imported.as_ref().is_some_and(|i| i.confidence >= 0.9) {
            return imported;
        }
        higher(imported, match_reference(r, self.ctx))
    }
}
