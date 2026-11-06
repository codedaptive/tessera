//! `JsImportResolver::re_export_source`: the module a file passes a name on from.

use super::js_import_resolver::JsImportResolver;
use crate::resolve::context::ResolutionContext;
use crate::resolve::types::{ReExport, UnresolvedRef};

impl JsImportResolver {
    /// The module the reference's file passes `name` on from with `export { name } from './x'` (or `export { name as
    /// alias } from './x'`), `name` being what that module calls it, when exactly one module does. A re-export binds no
    /// local name, so the file's import bindings never hold it.
    pub fn re_export_source(
        &self,
        name: &str,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<String> {
        let mut found: Option<&String> = None;
        let re_exports = self.file_re_exports(ctx, &r.file_path, r.language);
        for rex in re_exports.iter() {
            let ReExport::Named {
                original_name,
                source,
                ..
            } = rex
            else {
                continue;
            };
            if original_name != name {
                continue;
            }
            if found.is_some_and(|prior| prior != source) {
                return None;
            }
            found = Some(source);
        }
        found.cloned()
    }
}
