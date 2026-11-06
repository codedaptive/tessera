//! `SwiftTypes::seen_modules`: the module names code in a file sees.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::re_exports::ReExports;
use super::swift_types::SwiftTypes;
use crate::resolve::swift::module::swift_module_identity;

/// Adds the modules the module at `identity` re-exports to `seen`, queueing each new one in `pending`.
fn add(
    identity: &str,
    re_exports: &ReExports,
    seen: &mut BTreeSet<String>,
    pending: &mut Vec<String>,
) {
    for name in re_exports.by_identity.get(identity).into_iter().flatten() {
        if seen.insert(name.clone()) {
            pending.push(name.clone());
        }
    }
}

impl SwiftTypes<'_> {
    /// The module names code in `file_path` sees: those its own `import` nodes name, and, closed transitively, those any
    /// seen module re-exports, starting from the file's own module's re-exports. A name is matched to every module of
    /// that name that re-exports, as an `import` is matched by name alone.
    pub(super) fn seen_modules(&self, file_path: &str) -> Arc<BTreeSet<String>> {
        if let Some(hit) = self.memo.seen.get(file_path) {
            return hit;
        }
        let re_exports = self.re_exports();
        let mut seen: BTreeSet<String> = self.imported_modules(file_path).as_ref().clone();
        // Every name in `pending` is in `seen` and is walked once: a cycle of re-exports ends.
        let mut pending: Vec<String> = seen.iter().cloned().collect();
        if let Some(own) = swift_module_identity(file_path) {
            add(&own, &re_exports, &mut seen, &mut pending);
        }
        while let Some(name) = pending.pop() {
            for identity in re_exports.by_name.get(&name).into_iter().flatten() {
                add(identity, &re_exports, &mut seen, &mut pending);
            }
        }
        self.memo.seen.put(file_path.to_string(), Arc::new(seen))
    }
}
