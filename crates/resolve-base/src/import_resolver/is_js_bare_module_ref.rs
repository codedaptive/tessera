//! `JsImportResolver::is_js_bare_module_ref`: the module of an import written as one bare segment.

use super::is_js_path_specifier::is_js_path_specifier;
use super::js_import_resolver::JsImportResolver;
use crate::resolve::context::ResolutionContext;
use crate::resolve::import_path::is_esm_language;
use crate::resolve::types::UnresolvedRef;
use crate::shared::{EdgeKind, ReferenceKind};

impl JsImportResolver {
    /// A JS/TS `imports` reference to the module of an import named by one bare segment: `'config'` in `import {
    /// DEFAULT_THEME_MODE } from 'config'` under `"baseUrl": "src"`. Shaped like a package, it names a file only when
    /// `resolve_path` finds one (the app's `baseUrl` or catch-all `paths`, a workspace member); a real package stays
    /// unresolved. A name some import binds locally is that binding, not the module, and resolves as one.
    pub fn is_js_bare_module_ref(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
        if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports)
            || !is_esm_language(r.language)
            || is_js_path_specifier(&r.reference_name)
        {
            return false;
        }
        let imports = self.file_imports(ctx, &r.file_path, r.language);
        imports.iter().any(|m| m.source == r.reference_name)
            && !imports.iter().any(|m| m.local_name == r.reference_name)
    }
}
