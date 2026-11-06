//! Qualified name of a symbol whose declaration spells its owner (f2b04c92 tree-sitter.ts:2181-2188).

use crate::extract::tree_sitter::ExtractorContext;

impl ExtractorContext<'_> {
    /// The receiver is spelled relative to the enclosing C++ namespaces and may re-spell part of them, so it is
    /// anchored at the first prefix segment it names: the prefix before that anchor, then the receiver.
    /// `namespace_prefix` is only ever non-empty for C++, so other receivers pass through unchanged.
    pub(crate) fn compose_receiver_qualified_name(&self, receiver: &str, name: &str) -> String {
        let base = format!("{receiver}::{name}");
        let head = receiver.split("::").next().unwrap_or(receiver);
        let anchor = self
            .namespace_prefix
            .iter()
            .position(|segment| segment == head)
            .unwrap_or(self.namespace_prefix.len());
        let prefix = &self.namespace_prefix[..anchor];
        if prefix.is_empty() {
            base
        } else {
            format!("{}::{base}", prefix.join("::"))
        }
    }
}
