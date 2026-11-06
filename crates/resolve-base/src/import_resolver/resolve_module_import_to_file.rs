//! `JsImportResolver::resolve_module_import_to_file`: a whole-module import links to the module's file.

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
    /// `import * as ns from './x'` (namespace) and `import x from './x'` (default): the dependency is on the MODULE FILE.
    /// A default import binds a renamed local to whatever the module's default export is (`import articlesController
    /// from './article.controller'` for `export default router`), so the binding name can't be found as a symbol; link
    /// the file the import resolves to instead. An external module resolves to no file, so `import React from 'react'`
    /// makes no edge. A named import binds a symbol, not a module, and is left to symbol resolution.
    pub fn resolve_module_import_to_file(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        let reads_modules = matches!(
            r.language,
            Language::Typescript
                | Language::Tsx
                | Language::Javascript
                | Language::Jsx
                | Language::Arkts
        );
        if !reads_modules
            || r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports)
            || r.reference_name.contains('.')
        {
            return None;
        }
        for imp in self.file_imports(ctx, &r.file_path, r.language).iter() {
            if imp.local_name != r.reference_name || !(imp.is_namespace || imp.is_default) {
                continue;
            }
            let Some(module) = self.resolve_path(ctx, &imp.source, &r.file_path, r.language) else {
                continue;
            };
            if module == r.file_path {
                continue;
            }
            if let Some(node) = file_node_of(&module, ctx) {
                return Some(ResolvedRef::new(r, &node.id, 0.9, ResolvedBy::Import));
            }
        }
        None
    }
}
