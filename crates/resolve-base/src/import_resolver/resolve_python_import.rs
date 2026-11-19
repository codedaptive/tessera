//! `JsImportResolver::resolve_python_import`: a Python reference through its file's imports (fork `resolveViaImport`
//! for Python, import-resolver.ts:3357-3509 at 4fdda779).

use std::collections::HashSet;

use super::export_want::ExportWant;
use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::types::ResolvedBy;
use crate::types::ResolvedRef;
use crate::types::UnresolvedRef;
use ::shared::Language;

impl JsImportResolver {
    /// Resolves a Python reference in the fork's order:
    /// 1. a module import to the module's file (`resolve_python_module_import`);
    /// 2. a dotted name stops here: the fork's scope rewrite (`pythonImportsInScope`, :3649) leaves a bare name and an
    ///    `imports` reference as they are, and its module-member chase (`resolvePythonModuleMember`, :3698) only
    ///    serves a dotted one, which is not ported yet;
    /// 3. a name a bare `import X` or a from-import binds, as an `imports` reference, to the module file it names
    ///    (`resolve_python_submodule_import`);
    /// 4. a name a from-import binds to the definition its module exports, through `.py` barrels (`from .impl import
    ///    foo` in a package `__init__.py`, `from .more import *` filtered by `__all__`). A bare `import X` binds a
    ///    module, no definition, and is skipped.
    pub(super) fn resolve_python_import(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        if let Some(module) = self.resolve_python_module_import(r, ctx) {
            return Some(module);
        }
        if r.reference_name.contains('.') {
            return None;
        }
        if let Some(submodule) = self.resolve_python_submodule_import(r, ctx) {
            return Some(submodule);
        }
        for imp in self
            .file_imports(ctx, &r.file_path, Language::Python)
            .iter()
        {
            if imp.local_name != r.reference_name || imp.is_namespace {
                continue;
            }
            let Some(path) = self.resolve_path(ctx, &imp.source, &r.file_path, Language::Python)
            else {
                continue;
            };
            let want = ExportWant {
                is_default: false,
                is_namespace: false,
                exported_name: imp.exported_name.clone(),
                member_name: None,
            };
            if let Some(target) = self.find_exported_symbol(
                ctx,
                &path,
                &want,
                Language::Python,
                &mut HashSet::new(),
                0,
            ) {
                return Some(ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::Import));
            }
        }
        None
    }
}
