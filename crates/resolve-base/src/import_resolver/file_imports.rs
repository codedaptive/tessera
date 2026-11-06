//! `JsImportResolver::file_imports` and `file_re_exports`: what a file imports and re-exports, read once.

use std::rc::Rc;

use super::cache_key::cache_key;
use super::js_import_resolver::JsImportResolver;
use crate::resolve::context::ResolutionContext;
use crate::resolve::import_text::extract_import_mappings;
use crate::resolve::types::ImportMapping;
use crate::shared::Language;

impl JsImportResolver {
    /// The import bindings of `file` (none when the file cannot be read).
    pub fn file_imports(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        language: Language,
    ) -> Rc<Vec<ImportMapping>> {
        let key = cache_key(file, language, "");
        if let Some(hit) = self.imports.borrow().get(&key) {
            return hit.clone();
        }
        let mappings = ctx
            .read_file(file)
            .map(|content| extract_import_mappings(file, &content, language))
            .unwrap_or_default();
        let shared = Rc::new(mappings);
        self.imports.borrow_mut().insert(key, shared.clone());
        shared
    }
}
