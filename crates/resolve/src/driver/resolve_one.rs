//! `ReferenceResolver::resolve_one`: resolve one reference.

use super::gate_dart_self_reference::gate_dart_self_reference;
use super::gate_define_target::gate_define_target;
use super::go;
use super::has_any_possible_match::has_any_possible_match;
use super::resolve_function_ref::resolve_function_ref;
use super::ReferenceResolver;
use crate::name_match::gate_dart_local;
use crate::name_match::gate_language_match;
use crate::name_match::is_dart_chain_link;
use crate::name_match::match_by_qualified_name::erlang::erlang_existence_name;
use crate::rust::scope::match_rust_use_bound_name;
use crate::rust::RustCx;
use crate::swift::type_visibility::gate_swift_type_target;
use crate::swift::type_visibility::resolve_swift_qualified_supertype;
use ::resolve_base::type_parameters::gate_type_parameter;
use ::resolve_base::types::is_inheritance_ref;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

impl ReferenceResolver<'_> {
    /// The import strategy's answer, passed through the language gate: for a Rust path, the item it names through the
    /// modules (`via_rust_path`) first.
    pub(super) fn via_import(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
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
    pub(super) fn resolve_member_chain(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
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
    /// The imports target gate, the `#define` target gate, the Go target-kind gate, Swift type visibility, generic
    /// parameters, Dart parameters and locals, Rust scope and the Dart self-reference drop gate every answer, in that
    /// order (fork `index.ts:1617-1636`). Rust receiver chains normalize before any strategy or gate; the returned edge
    /// retains the original reference spelling.
    pub fn resolve_one(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if let Some(by_name) = crate::rust::receivers::rust_chained_call_by_name(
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
        let found = gate_define_target(self.gate_imports_target(self.resolve_one_inner(r), r), r, self.ctx);
        let found = self.gate_go_target_kind(found, r);
        let found = gate_swift_type_target(found, r, self.ctx, &self.swift);
        let found = gate_type_parameter(found, r, self.ctx, &self.type_parameters);
        let found = gate_dart_local(found, r, self.ctx, &self.exact);
        gate_dart_self_reference(self.gate_rust_scope(found, r), r)
    }

    /// A Dart chain link, authoritative Rust bindings and qualified Swift inheritance precede admission. An admitted
    /// function value bypasses framework resolution; other admitted references enter the framework pass before ordinary
    /// routing. The pre-filter looks up an Erlang reference without its call-site arity (`erlang_existence_name`).
    fn resolve_one_inner(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        // A later Dart chain link (`a.withEmail(e).withPassword(p)`) arrives bare. The fork's typed `matchDartChainLink`
        // (name-matcher.ts:5370-5406) is not ported: a chain link links nothing here, where the fork may link a member
        // of its typed receiver.
        if is_dart_chain_link(r, self.ctx, &self.exact) {
            return None;
        }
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
        let admitted = self.imports.is_some_and(|i| i.admits(r, self.ctx))
            || self
                .frameworks_for(r.language)
                .iter()
                .any(|framework| framework.claims_reference(&r.reference_name));
        if !admitted && !has_any_possible_match(&erlang_existence_name(r), self.ctx) {
            return None;
        }
        if r.reference_kind == ReferenceKind::FunctionRef {
            return self.resolve_function_value(r);
        }
        self.resolve_framework_or_ordinary(r)
    }

    /// No ordinary name runner-up after visibility rejection; a retained framework, import or scoped retry may answer.
    /// A Go name written through a package must name a project symbol of that package (`go::is_go_qualifier_visible`,
    /// fork `src/resolution/name-matcher.ts:4194-4200`); Rust uses typed marks.
    pub(super) fn visible_name_match(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        self.match_name(r).filter(|m| {
            self.ctx.get_node_by_id(&m.target_node_id).is_none_or(|target| {
                go::is_go_qualifier_visible(&target, r, self.ctx, &self.go)
                    && self.rust.is_visible_target(&target, r, self.ctx)
            })
        })
    }
}
