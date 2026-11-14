//! `ReferenceResolver::clear_caches`.

use super::ReferenceResolver;

impl ReferenceResolver<'_> {
    /// Clear graph, file and framework memoization without refreshing detection or per-language framework selections.
    /// Use `initialize` when changed files or graph data may change which frameworks detect.
    pub fn clear_caches(&mut self) {
        self.type_parameters.clear();
        self.swift.clear();
        self.rust.clear();
        self.exact.clear();
        self.go.clear();
        for framework in self.frameworks.all() {
            framework.clear_caches();
        }
    }
}
