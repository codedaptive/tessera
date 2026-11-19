//! `JsImportResolver::resolve_path`: `resolve_import_path`, or `resolve_python_module` for Python, remembered.

use super::cache_key::cache_key;
use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::import_path::build_python_module_index;
use crate::import_path::resolve_import_path;
use crate::import_path::resolve_python_module;
use ::shared::Language;

impl JsImportResolver {
    /// The project file `source`, written in `from_file`, names (see `resolve_import_path`). Python names modules, not
    /// paths: its relative and absolute specifiers alike resolve through `resolve_python_module`, over the module index
    /// built on first use (import-resolver.ts:457-461 at 4fdda779). Remembered per language, importing file and
    /// specifier: the answer depends on nothing else within a run.
    pub fn resolve_path(
        &self,
        ctx: &dyn ResolutionContext,
        source: &str,
        from_file: &str,
        language: Language,
    ) -> Option<String> {
        let key = cache_key(from_file, language, source);
        if let Some(hit) = self.paths.borrow().get(&key) {
            return hit.clone();
        }
        let resolved = if language == Language::Python {
            let index = self
                .python_modules
                .get_or_init(|| build_python_module_index(ctx));
            resolve_python_module(source, from_file, index)
        } else {
            resolve_import_path(source, from_file, language, ctx, &self.cfg)
        };
        self.paths.borrow_mut().insert(key, resolved.clone());
        resolved
    }
}
