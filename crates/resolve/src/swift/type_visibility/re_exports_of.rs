//! `SwiftTypes::re_exports`: the project's `@_exported import`s.

use std::sync::Arc;

use super::is_exported_import::is_exported_import;
use super::re_exports::ReExports;
use super::swift_types::SwiftTypes;
use crate::swift::module::swift_module;
use crate::swift::module::swift_module_identity;
use ::shared::Language;
use ::shared::NodeKind;

impl SwiftTypes<'_> {
    /// Every Swift import node, kept only where it is `@_exported` and its file is in a derivable SwiftPM module (a
    /// re-export from a file in no module re-exports into no module another file can import; that file's own imports
    /// already count for it). Swift's `@_exported` is module-wide: one file's re-export is seen by every importer of
    /// the module, and by every file of the module itself. Read once.
    pub(super) fn re_exports(&self) -> Arc<ReExports> {
        if let Some(Some(hit)) = self.memo.re_exports.lock().ok().map(|g| g.clone()) {
            return hit;
        }
        let mut found = ReExports::default();
        for file in self.ctx.get_all_files() {
            let Some(identity) = swift_module_identity(&file) else {
                continue;
            };
            for node in self.ctx.shared_nodes_in_file(&file).iter() {
                if node.kind != NodeKind::Import
                    || node.language != Language::Swift
                    || !is_exported_import(node)
                {
                    continue;
                }
                let module = node.name.split('.').next().unwrap_or("").to_string();
                if !found.by_identity.contains_key(&identity) {
                    if let Some(own) = swift_module(&file) {
                        found
                            .by_name
                            .entry(own.name)
                            .or_default()
                            .insert(identity.clone());
                    }
                }
                found
                    .by_identity
                    .entry(identity.clone())
                    .or_default()
                    .insert(module);
            }
        }
        let found = Arc::new(found);
        if let Ok(mut slot) = self.memo.re_exports.lock() {
            *slot = Some(Arc::clone(&found));
        }
        found
    }
}
