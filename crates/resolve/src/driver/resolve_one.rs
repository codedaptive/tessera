//! `ReferenceResolver::resolve_one`: resolve one reference.

use super::existence_name::existence_name;
use super::go;
use super::has_any_possible_match::has_any_possible_match;
use super::is_js_built_in_or_external::is_js_built_in_or_external;
use super::resolve_function_ref::resolve_function_ref;
use super::ReferenceResolver;
use crate::name_match::gate_language_match;
use crate::name_match::is_dart_chain_link;
use crate::name_match::is_objc_declared_type_ref;
use crate::name_match::match_by_exact_name;
use crate::name_match::match_dart_chain_link;
use crate::rust::scope::match_rust_use_bound_name;
use crate::rust::RustCx;
use crate::swift::type_visibility::resolve_swift_qualified_supertype;
use ::resolve_base::types::is_inheritance_ref;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

impl ReferenceResolver<'_> {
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
    /// Every answer passes the gates of `gate_answer`. Rust receiver chains normalize before any strategy or gate; the
    /// returned edge retains the original reference spelling.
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
        self.gate_answer(self.resolve_one_inner(r), r)
    }

    /// The type an Objective-C struct member or alias is declared with (exact name only) and a Dart chain link are
    /// answered first; a JS-family built-in or external name (`is_js_built_in_or_external`) is then dropped; then
    /// authoritative Rust bindings and qualified Swift inheritance precede admission. An admitted function value bypasses
    /// framework resolution; other admitted references enter the framework pass before ordinary routing. The pre-filter
    /// looks up an ArkTS attribute without its leading dot and an Erlang reference without its call-site arity
    /// (`existence_name`).
    fn resolve_one_inner(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        // Fork src/resolution/index.ts:1697-1698: an ObjC declared type is a visible type; no other strategy sees it.
        if is_objc_declared_type_ref(r) {
            return match_by_exact_name(r, self.ctx, &self.rust, &self.exact, &self.go);
        }
        // A later Dart chain link (`a.withEmail(e).withPassword(p)`) arrives bare: it links the member its typed
        // receiver reaches, or nothing, never a member found by its name alone (fork `matchDartChainLink`,
        // name-matcher.ts:5382-5406, called at index.ts:1719). The answer still passes `gate_answer`.
        if is_dart_chain_link(r, self.ctx, &self.exact) {
            return match_dart_chain_link(r, self.ctx, &self.exact);
        }
        // A JS-family runtime global, library call or React hook is no project symbol, whatever its kind: the
        // reference stays unresolved (fork index.ts:1774-1778, `isBuiltInOrExternal` :3743-3771).
        if is_js_built_in_or_external(r, self.ctx, &self.type_imports) {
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
        if !admitted && !has_any_possible_match(&existence_name(r), self.ctx) {
            return None;
        }
        if r.reference_kind == ReferenceKind::FunctionRef {
            return self.resolve_function_value(r);
        }
        self.resolve_framework_or_ordinary(r)
    }

    /// No ordinary name runner-up after visibility rejection; a retained framework, import or scoped retry may answer.
    /// A Go name written through a package must name a project symbol of that package (`go::is_go_qualifier_visible`,
    /// fork `src/resolution/name-matcher.ts:4194-4200`); a Go target must also be visible from the reference's file
    /// (`is_go_name_visible`, fork `:4251`); Rust uses typed marks.
    pub(super) fn visible_name_match(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        self.match_name(r).filter(|m| {
            self.ctx.get_node_by_id(&m.target_node_id).is_none_or(|target| {
                go::is_go_qualifier_visible(&target, r, self.ctx, &self.go)
                    && self.rust.is_visible_target(&target, r, self.ctx, &self.go)
            })
        })
    }
}
