//! A Pascal unit, program or library as a module node (tree-sitter.ts:8952-8966).

use super::super::{ExtractorContext, NodeExtra};
use super::pascal_named_child;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The module takes its `moduleName`, or the file's name without its extension when that is empty. Its sections
    /// are visited with the file, not the module, as their parent.
    pub(crate) fn extract_pascal_module(&mut self, node: Node) {
        let written = pascal_named_child(node, "moduleName").map_or("", |name| self.walk_source().node_text(name));
        let name = if written.is_empty() { file_stem(self.file_path) } else { written };
        self.create_node(NodeKind::Module, name, node, NodeExtra::default());
        self.visit_named_children(node);
    }
}

/// `path.basename(filePath).replace(/\.[^.]+$/, '')`: the last path segment less its last `.` and what follows it,
/// when something follows it.
fn file_stem(path: &str) -> &str {
    let base = path.rsplit('/').next().unwrap_or(path);
    match base.rfind('.') {
        Some(dot) if dot + 1 < base.len() => &base[..dot],
        _ => base,
    }
}
