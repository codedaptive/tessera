//! Qualified name from the semantic scope only, never the file path (f2b04c92 tree-sitter.ts:2205-2225).

use crate::extract::tree_sitter::ExtractorContext;
use crate::shared::NodeKind;

impl ExtractorContext<'_> {
    /// C++ namespaces lead; an owner with a written scope or object path replaces everything before it,
    /// since that path already carries its own scope.
    pub(crate) fn build_qualified_name(&self, name: &str) -> String {
        let mut parts: Vec<&str> = self.namespace_prefix.iter().map(String::as_str).collect();
        for id in &self.node_stack {
            if let Some(path) = self.object_path_owners.get(id) {
                parts.clear();
                parts.push(path);
                continue;
            }
            if let Some(node) = self
                .result
                .nodes
                .iter()
                .find(|n| n.id == *id && n.kind != NodeKind::File)
            {
                parts.push(&node.name);
            }
        }
        parts.push(name);
        parts.join("::")
    }
}
