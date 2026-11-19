//! `JsImportResolver::resolve_python_submodule_import`: a name a Python from-import binds, linked to the submodule
//! it names (the Python branch of fork `resolveModuleImportToFile`, import-resolver.ts:3916-3962 at 4fdda779).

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
    /// Links the `imports` reference of a name `from P import N` binds (`from . import certs`, `from lib import tool as
    /// t`) to the file of submodule `P.N`, by the exported name so an alias still reaches the real module, unless
    /// package `P` itself binds `N` (`python_package_binds`). `None` for a dotted name, another reference kind, a
    /// submodule that is the reference's own file or has no file node.
    ///
    /// A bare `import X` (a namespace mapping) is skipped. The fork links it to `X/__init__.py` (its fixture case5),
    /// but the promoted RIT `rit_python_bare_and_stdlib_imports_do_not_bind_project_files`
    /// (crates/tessera/tests/resolve/promoted_rits/python_imports.rs) pins no edge for it; S-204 rules to follow the
    /// fork, and `zut_correct_fork_links_a_bare_package_import_to_its_init` holds the fork's answer, ignored until the
    /// follow-on order `resolve-python-bare-import` ports the link.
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
            if imp.local_name != r.reference_name || imp.is_namespace {
                continue;
            }
            if self.python_package_binds(imp, &r.file_path, ctx) {
                continue;
            }
            // Only a namespace mapping exports `*`, so the exported name is always the submodule's (the fork's `*` to
            // local-name case cannot arise here).
            let separator = if imp.source.ends_with('.') { "" } else { "." };
            let module_path = format!("{}{separator}{}", imp.source, imp.exported_name);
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
