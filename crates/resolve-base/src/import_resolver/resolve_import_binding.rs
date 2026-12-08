//! `JsImportResolver::resolve_import_binding`: what one import of the file gives a reference.

use std::collections::HashSet;

use super::export_want::ExportWant;
use super::is_stated_default_export::is_stated_default_export;
use super::js_import_resolver::JsImportResolver;
use super::resolve_static_member::resolve_static_member;
use super::resolve_via_import::CONFIDENCE;
use crate::context::ResolutionContext;
use crate::import_path::is_esm_language;
use crate::types::ImportMapping;
use crate::types::ResolvedBy;
use crate::types::ResolvedRef;
use crate::types::UnresolvedRef;
use ::shared::Node;

impl JsImportResolver {
    /// What `imp` gives `r` when it binds `r`'s name or the receiver of `Name.member`: the export the import names,
    /// through re-export chains; `None` when it binds neither, or binds no answer (import-resolver.ts:3404-3510 at
    /// 4fdda779). A member read through a non-namespace binding goes on:
    /// - Through a default binding (ES-module family only), the member is first looked up as what the module exports
    ///   under that name, `require('./m')` being the whole module. Where the default found is only the guess at the
    ///   module's first export (not `is_stated_default_export`), that export wins, even where no default is found
    ///   at all (:3433-3438).
    /// - Otherwise the member of a named class import (`Foo.bar()`) resolves to the member; else the module's export
    ///   of that name (`module.exports = main; module.exports.extra = ...`, :3488); else, under a guessed default,
    ///   nothing, since the receiver is unknown (:3499); else the binding's own target.
    ///
    /// The fork's object-literal and imported-instance member steps between them (:3458-3485) are not taken here: a
    /// member read through an imported object or instance (`d.f()` after `import { d }`) links the binding's own
    /// target, the constant `d` (`member_target`).
    pub(super) fn resolve_import_binding(
        &self,
        imp: &ImportMapping,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        let member = r
            .reference_name
            .strip_prefix(imp.local_name.as_str())
            .and_then(|rest| rest.strip_prefix('.'));
        if imp.local_name != r.reference_name && member.is_none() {
            return None;
        }
        let path = self.resolve_path(ctx, &imp.source, &r.file_path, r.language)?;
        let want = export_want(imp, r);
        let find = |want: &ExportWant| {
            self.find_exported_symbol(ctx, &path, want, r.language, &mut HashSet::new(), 0)
        };
        let target = find(&want);
        let member_read = member.filter(|_| !imp.is_namespace);
        let through_default = member_read.filter(|_| imp.is_default && is_esm_language(r.language));
        let exported = through_default.and_then(|member| {
            find(&ExportWant {
                is_default: false,
                is_namespace: true,
                member_name: Some(member.to_string()),
                ..want.clone()
            })
        });
        let guessed = through_default.is_some()
            && !target
                .as_ref()
                .is_some_and(|t| is_stated_default_export(t, ctx));
        let link = |node: &Node| Some(ResolvedRef::new(r, &node.id, CONFIDENCE, ResolvedBy::Import));
        if let (true, Some(exported)) = (guessed, &exported) {
            return link(exported);
        }
        let target = target?;
        let node = match member_read {
            Some(_) => member_target(target, r, &imp.local_name, exported, guessed, ctx)?,
            None => target,
        };
        link(&node)
    }
}

/// The export `imp` names, as `find_exported_symbol` looks for it (:3419-3423).
fn export_want(imp: &ImportMapping, r: &UnresolvedRef) -> ExportWant {
    ExportWant {
        is_default: imp.is_default,
        is_namespace: imp.is_namespace,
        exported_name: if imp.is_default {
            "default".to_string()
        } else {
            imp.exported_name.clone()
        },
        // The fork's `ref.referenceName.replace(imp.localName + '.', '')` (:3420-3422): the name itself when it
        // reads no member.
        member_name: imp
            .is_namespace
            .then(|| r.reference_name.replacen(&format!("{}.", imp.local_name), "", 1)),
    }
}

/// What a member read through the non-namespace binding `local_name` links to, once the binding's `target` is found:
/// the member of a named class import, else the module's `exported` member, else nothing under a `guessed` default,
/// else `target` itself (:3448-3505).
fn member_target(
    target: Node,
    r: &UnresolvedRef,
    local_name: &str,
    exported: Option<Node>,
    guessed: bool,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    // `Foo.bar()` on a NAMED class import: `Foo` resolved to the class; descend to the member, or the call would link
    // to the class and be promoted to an `instantiates` edge.
    match resolve_static_member(&target, r, local_name, ctx).or(exported) {
        Some(found) => Some(found),
        None if guessed => None,
        None => Some(target),
    }
}
