//! `JsImportResolver::resolve_path`: `resolve_import_path`, remembered.

use super::cache_key::cache_key;
use super::js_import_resolver::JsImportResolver;
use crate::resolve::context::ResolutionContext;
use crate::resolve::import_path::resolve_import_path;
use crate::shared::Language;

impl JsImportResolver {
    /// The project file `source`, written in `from_file`, names (see `resolve_import_path`). Remembered per language,
    /// importing file and specifier: the answer depends on nothing else within a run.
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
        let resolved = resolve_import_path(source, from_file, language, ctx, &self.cfg);
        self.paths.borrow_mut().insert(key, resolved.clone());
        resolved
    }
}
