//! `ReferenceResolver::clear_caches`.

use super::ReferenceResolver;

impl ReferenceResolver<'_> {
    /// Drop what the resolver memoized from the graph (the fork's `clearCaches`): call it when the graph changed and
    /// the resolver is kept.
    pub fn clear_caches(&mut self) {
        self.type_parameters.clear();
        self.swift.clear();
        self.rust.clear();
    }
}
