//! `JsImportResolver::file_re_exports`: what a file re-exports, read once.

use std::rc::Rc;

use super::is_js_family_file::is_js_family_file;
use super::js_import_resolver::JsImportResolver;
use crate::resolve::context::ResolutionContext;
use crate::resolve::import_text::extract_re_exports;
use crate::resolve::types::ReExport;
use crate::shared::Language;

impl JsImportResolver {
    /// The `export ... from` declarations of `file` (none when the file cannot be read).
    pub fn file_re_exports(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        language: Language,
    ) -> Rc<Vec<ReExport>> {
        let key = file.to_string();
        if let Some(hit) = self.re_exports.borrow().get(&key) {
            return hit.clone();
        }
        // What matters is the BARREL file's own language, not the importer's: a Svelte or Vue importer threads its
        // language down the chase, which would make the scan of a `.ts` barrel return nothing.
        let lower = file.to_ascii_lowercase();
        let barrel_language = if is_js_family_file(&lower) || lower.ends_with(".ets") {
            Language::Typescript
        } else {
            language
        };
        let found = ctx
            .read_file(file)
            .map(|content| extract_re_exports(&content, barrel_language))
            .unwrap_or_default();
        let shared = Rc::new(found);
        self.re_exports.borrow_mut().insert(key, shared.clone());
        shared
    }
}
