//! The node object literal the fork's tag walk writes for a component, interface, function or include tag.

use super::CfmlExtractor;
use ::extract_base::markup::markup_node;
use ::shared::Node;
use ::shared::NodeKind;

impl CfmlExtractor<'_> {
    /// A `kind` node `name`, qualified `qualified_name`, spanning `syntax` (lines one-based, columns in UTF-16
    /// units) in the file's language. Its id is the allocator's for `kind`, `name` and the span's start, so two
    /// tags of one name on one line differ by column.
    pub(super) fn tag_node(&mut self, kind: NodeKind, name: &str, qualified_name: String, syntax: ::tree_sitter::Node) -> Node {
        let (start_line, start_column) = self.position(syntax.start_position(), syntax.start_byte());
        let (end_line, end_column) = self.position(syntax.end_position(), syntax.end_byte());
        let id = self.node_ids.generate(self.file_path, kind.as_str(), name, start_line, start_column);
        let mut node = markup_node(id, kind, name, qualified_name, self.file_path, self.language, self.now);
        node.start_line = start_line;
        node.end_line = end_line;
        node.start_column = start_column;
        node.end_column = end_column;
        node
    }
}
