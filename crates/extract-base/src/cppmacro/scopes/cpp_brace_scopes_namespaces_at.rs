//! `CppBraceScopes::namespaces_at`: the fork's `namespacesAt`.

use super::CppBraceScopes;

impl CppBraceScopes {
    /// The named namespaces whose braces hold `offset`, outermost first, as written (`a::b`).
    pub(crate) fn namespaces_at(&self, offset: usize) -> Vec<String> {
        self.namespaces.at(offset)
    }
}
