//! The fork's `addTagExpression` (cfml-extractor.ts).

use super::{CfmlExtractor, TagExpression};
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// Records the expression `node`, owned by `scope_id`, for `extract_tag_expressions`; an empty one is skipped.
    pub(super) fn add_tag_expression(&mut self, node: Node, scope_id: &str) {
        if node.end_byte() <= node.start_byte() {
            return;
        }
        let (line, column) = self.position(node.start_position(), node.start_byte());
        self.tag_expressions.push(TagExpression {
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            row: line - 1,
            column,
            text_column: 0,
            scope_id: scope_id.to_string(),
        });
    }
}
