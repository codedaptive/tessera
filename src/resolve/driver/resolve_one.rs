//! `ReferenceResolver::resolve_one`: resolve one reference.

use super::has_any_possible_match::has_any_possible_match;
use super::higher_confidence::higher_confidence;
use super::is_chain_call::is_chain_call;
use super::is_unresolved_js_member_call::is_unresolved_js_member_call;
use super::match_rust_scoped_fallback::match_rust_scoped_fallback;
use super::resolve_function_ref::resolve_function_ref;
use super::ReferenceResolver;
use crate::resolve::name_match::{gate_language_match, match_reference};
use crate::resolve::rust::scope::match_rust_use_bound_name;
use crate::resolve::rust::RustCx;
use crate::resolve::swift::type_visibility::{
    gate_swift_type_target, resolve_swift_qualified_supertype,
};
use crate::resolve::type_parameters::gate_type_parameter;
use crate::resolve::types::{is_inheritance_ref, ResolvedRef, UnresolvedRef};
use crate::shared::{Language, NodeKind, ReferenceKind};

impl ReferenceResolver<'_> {
    /// The import strategy's answer, passed through the language gate: for a Rust path, the item it names through the
    /// modules (`via_rust_path`) first.
    fn via_import(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if let Some(path) = self.via_rust_path(r) {
            return gate_language_match(Some(path), r, self.ctx);
        }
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
    /// Swift type visibility, generic parameters and Rust scope gate every answer. Rust receiver chains normalize
    /// before any strategy or gate; the returned edge retains the original reference spelling.
    pub fn resolve_one(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if let Some(by_name) = crate::resolve::rust::receivers::rust_chained_call_by_name(
            r,
            RustCx {
                ctx: self.ctx,
                memo: &self.rust,
            },
        ) {
            return self.resolve_one(&by_name).map(|mut found| {
                found.original = r.clone();
                found
            });
        }
        let found = gate_swift_type_target(self.resolve_one_inner(r), r, self.ctx, &self.swift);
        let found = gate_type_parameter(found, r, self.ctx, &self.type_parameters);
        self.gate_rust_scope(found, r)
    }

    /// The strategies (the spine of the fork's `resolveOneInner`). A name nothing carries is dropped unless the
    /// import strategy admits it. A `function_ref` has its own path. Otherwise the import answer (returned at once
    /// from 0.9) and the name match, when its target is visible from the reference's file, compete, the higher
    /// confidence winning. If neither answers, only a validated Rust scoped-chain retry may supply a result.
    fn resolve_one_inner(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        // A bare Rust name a `use` renames, or a local binds where it is written, is what the scope says: the renamed
        // item, which no declaration carries by that name (the pre-filter would drop it), or the local (nothing).
        if let Some(bound) = match_rust_use_bound_name(
            r,
            RustCx {
                ctx: self.ctx,
                memo: &self.rust,
            },
        ) {
            return gate_language_match(bound, r, self.ctx);
        }
        // A qualified Swift inheritance entry (`class QC: Kit.Runner`) is the type its path names or nothing: no
        // declaration is named `Kit.Runner`, so the pre-filter would drop it, and a name match on the last segment
        // could only guess past the qualifier.
        if r.language == Language::Swift && is_inheritance_ref(r) && r.reference_name.contains('.')
        {
            let found = resolve_swift_qualified_supertype(r, self.ctx, &self.swift);
            return gate_language_match(found, r, self.ctx);
        }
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
            let found = match_reference(r, self.ctx, &self.swift, &self.rust);
            return gate_language_match(found, r, self.ctx);
        }
        self.ordinary_or_scoped_match(r)
    }

    /// Only an empty ordinary candidate set permits the scoped-only retry; outer gates still decide its answer.
    fn ordinary_or_scoped_match(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let imported = self.via_import(r);
        if imported.as_ref().is_some_and(|i| i.confidence >= 0.9) {
            return imported;
        }
        higher_confidence(imported, self.visible_name_match(r))
            .or_else(|| match_rust_scoped_fallback(r, self.ctx, &self.swift))
    }

    /// No ordinary name runner-up after visibility rejection; the import or scoped retry may answer. Rust uses typed marks.
    fn visible_name_match(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        self.match_name(r).filter(|m| {
            self.ctx
                .get_node_by_id(&m.target_node_id)
                .is_none_or(|target| self.rust.is_visible_target(&target, r, self.ctx))
        })
    }
}
