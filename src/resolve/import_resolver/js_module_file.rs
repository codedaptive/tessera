//! `JsImportResolver::js_module_file`: the file a module reference names.

use super::is_js_path_import_ref::is_js_path_import_ref;
use super::js_import_resolver::JsImportResolver;
use crate::resolve::context::ResolutionContext;
use crate::resolve::types::UnresolvedRef;

impl JsImportResolver {
    /// The file a JS/TS module reference names, the way `resolve_via_import` reads it: a path (`../lib/a`, `@/lib/x`), a
    /// scoped package a `tsconfig` path or a workspace member maps to the project, or a bare module under a `baseUrl`.
    /// `None` for any other reference, and for one that names no file of the project but its own.
    pub fn js_module_file(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<String> {
        if !is_js_path_import_ref(r) && !self.is_js_bare_module_ref(r, ctx) {
            return None;
        }
        self.resolve_path(ctx, &r.reference_name, &r.file_path, r.language)
            .filter(|file| *file != r.file_path)
    }
}
