//! `JsImportResolver::file_re_exports`: what a file re-exports, read once.

use std::rc::Rc;

use super::is_js_family_file::is_js_family_file;
use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::import_text::extract_re_exports;
use crate::types::ReExport;
use ::shared::Language;

impl JsImportResolver {
    /// The re-exports of `file` (none when the file cannot be read).
    ///
    /// Memoized by the file alone, as the fork's re-export memo is (index.ts:1260-1277 at 4fdda779): a barrel that
    /// is neither script nor `.py` is read in the language of the first importer that asks, and every later importer
    /// gets that reading. A fork bug kept for parity (R-5, S-7 item 3);
    /// `zut_correct_a_non_script_barrel_is_read_in_each_importers_language` holds the correct answer.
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
        // language down the chase, which would make the scan of a `.ts` barrel return nothing. A `.py` barrel (a
        // package `__init__.py`) re-exports through its imports, so it is read as Python.
        let lower = file.to_ascii_lowercase();
        let barrel_language = if is_js_family_file(&lower) || lower.ends_with(".ets") {
            Language::Typescript
        } else if lower.ends_with(".py") {
            Language::Python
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
