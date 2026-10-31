//! `JsImportResolver::new`.

use super::js_import_resolver::JsImportResolver;

impl JsImportResolver {
    /// A resolver with empty caches.
    pub fn new() -> Self {
        Self::default()
    }
}
