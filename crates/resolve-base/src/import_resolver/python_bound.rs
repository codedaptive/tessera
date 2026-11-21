//! `JsImportResolver::python_bound`: the symbol a Python module binds under a name (fork `bound`,
//! import-resolver.ts:3755-3765 at 4fdda779).

use std::collections::HashSet;

use super::export_want::ExportWant;
use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use ::shared::{Language, Node};

impl JsImportResolver {
    /// The symbol `name` as the module at `file` binds it (fork `bound`, :3755-3765): a module-level def, never a
    /// method or a nested def, or a name the module re-exports from elsewhere (`from .impl import foo` in a package
    /// `__init__.py`).
    pub(super) fn python_bound(&self, ctx: &dyn ResolutionContext, file: &str, name: &str) -> Option<Node> {
        let want = &ExportWant {
            is_default: false,
            is_namespace: false,
            exported_name: name.to_string(),
            member_name: None,
        };
        self.find_exported_symbol(ctx, file, want, Language::Python, &mut HashSet::new(), 0)
    }
}
