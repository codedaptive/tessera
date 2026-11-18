//! A Pascal class's ancestors (tree-sitter.ts:9215-9234).

use super::super::ExtractorContext;
use crate::markup::bare_ref;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The `typeref` children of a `declClass`, in order: the first is the class it extends, every later one an
    /// interface it implements. Each is a reference from `class_id` at the ancestor's name.
    pub(crate) fn extract_pascal_inheritance(&mut self, declared: Node, class_id: &str) {
        let mut cursor = declared.walk();
        let ancestors = declared.named_children(&mut cursor).filter(|c| c.kind() == "typeref");
        for (i, ancestor) in ancestors.enumerate() {
            let kind = if i == 0 { EdgeKind::Extends } else { EdgeKind::Implements };
            let (line, column) = self.position(self.layer.start_position(ancestor).row, self.layer.start_byte(ancestor));
            let name = self.walk_source().node_text(ancestor).to_string();
            self.result.unresolved_references.push(bare_ref(class_id, name, kind, line, column));
        }
    }
}
