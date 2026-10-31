//! `CppBraceScopes::at_namespace_scope`: the fork's `atNamespaceScope`.

use super::CppBraceScopes;

impl CppBraceScopes {
    /// Whether `offset` is at namespace scope: every brace around it opens a namespace, named or not, and none a
    /// class, a function or a linkage block.
    pub(crate) fn at_namespace_scope(&self, offset: usize) -> bool {
        self.scopes.at(offset).iter().all(|&is_namespace| is_namespace)
    }
}
