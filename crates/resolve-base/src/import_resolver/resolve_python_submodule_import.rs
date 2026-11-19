//! `JsImportResolver::resolve_python_submodule_import`: a name a Python import binds, linked to the module file it
//! names (fork `resolveModuleImportToFile` for Python, import-resolver.ts:3916-3964 at 4fdda779).

use super::file_node_of::file_node_of;
use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::types::ResolvedBy;
use crate::types::ResolvedRef;
use crate::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

impl JsImportResolver {
    /// Links the `imports` reference of a name a Python import binds to the file of the module it names, taking the
    /// file's mappings in order; the first that resolves wins:
    /// - a bare `import a.b` or `import a.b as x` (a namespace mapping, local name `b` or `x`) links to module `a.b`
    ///   itself, so `import pkg` reaches `pkg/__init__.py` (fork :3928-3936);
    /// - a name `from P import N` binds (`from . import certs`, `from lib import tool as t`) links to submodule `P.N`,
    ///   by the exported name so an alias still reaches the real module, unless package `P` itself binds `N`
    ///   (`python_package_binds`).
    ///
    /// `None` for a dotted name, another reference kind, or when no mapping's module has a file in the index that is
    /// not the reference's own file and has a file node.
    pub(super) fn resolve_python_submodule_import(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports)
            || r.reference_name.contains('.')
        {
            return None;
        }
        for imp in self
            .file_imports(ctx, &r.file_path, Language::Python)
            .iter()
        {
            if imp.local_name != r.reference_name {
                continue;
            }
            let module_path = if imp.is_namespace {
                imp.source.clone()
            } else if self.python_package_binds(imp, &r.file_path, ctx) {
                continue;
            } else {
                // The exported-name join is the from-import case only: a from-import mapping never exports `*` (only
                // a namespace mapping does), so the fork's `*` to local-name case cannot arise here.
                let separator = if imp.source.ends_with('.') { "" } else { "." };
                format!("{}{separator}{}", imp.source, imp.exported_name)
            };
            let Some(file) = self.resolve_path(ctx, &module_path, &r.file_path, Language::Python)
            else {
                continue;
            };
            if file == r.file_path {
                continue;
            }
            if let Some(node) = file_node_of(&file, ctx) {
                return Some(ResolvedRef::new(r, &node.id, 0.9, ResolvedBy::Import));
            }
        }
        None
    }
}
