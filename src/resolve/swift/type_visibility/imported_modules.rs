//! `SwiftTypes::imported_modules`: the module names a file imports.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::swift_types::SwiftTypes;
use crate::shared::NodeKind;

impl SwiftTypes<'_> {
    /// The module names a file's `import` nodes name: each import's name before its first `.`.
    pub(super) fn imported_modules(&self, file_path: &str) -> Arc<BTreeSet<String>> {
        if let Some(hit) = self.memo.imports.get(file_path) {
            return hit;
        }
        let names: BTreeSet<String> = self
            .ctx
            .get_nodes_in_file(file_path)
            .iter()
            .filter(|n| n.kind == NodeKind::Import)
            .map(|n| n.name.split('.').next().unwrap_or("").to_string())
            .collect();
        self.memo
            .imports
            .put(file_path.to_string(), Arc::new(names))
    }
}
