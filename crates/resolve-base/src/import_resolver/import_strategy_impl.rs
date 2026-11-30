//! `ImportStrategy for JsImportResolver`: how the driver asks it.

use super::is_js_path_import_ref::is_js_path_import_ref;
use super::js_import_resolver::JsImportResolver;
use super::jvm::resolve_jvm_import;
use crate::context::ResolutionContext;
use crate::driver::ImportStrategy;
use crate::types::ResolvedRef;
use crate::types::UnresolvedRef;

impl ImportStrategy for JsImportResolver {
    /// A Java or Kotlin import by its qualified name first (fork `index.ts:1952` tries `resolveJvmImport` ahead of the
    /// general `resolveViaImport` at `:2052`), then the ES-module, C, C++, COBOL and Python resolution.
    fn resolve_via_import(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        resolve_jvm_import(r, ctx).or_else(|| JsImportResolver::resolve_via_import(self, r, ctx))
    }

    /// A JS path import (it names a file, so no node carries its name), or a name its file imports (a re-export chain
    /// may still reach it when no node in the project is called that).
    fn admits(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
        if is_js_path_import_ref(r) {
            return true;
        }
        let imports = self.file_imports(ctx, &r.file_path, r.language);
        imports.iter().any(|imp| {
            r.reference_name == imp.local_name
                || r.reference_name
                    .strip_prefix(imp.local_name.as_str())
                    .is_some_and(|rest| rest.starts_with('.'))
        })
    }

    fn binds_namespace(&self, r: &UnresolvedRef, root: &str, ctx: &dyn ResolutionContext) -> bool {
        self.file_imports(ctx, &r.file_path, r.language)
            .iter()
            .any(|imp| imp.is_namespace && imp.local_name == root)
    }
}
