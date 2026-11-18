//! A class expression's head, `class Widget extends Base` (f2b04c92 tree-sitter.ts:470-472).

use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// The source from the class to its body, trailing blanks removed.
pub(crate) fn class_expression_head(source: &WalkSource<'_>, node: Node, body: Node) -> String {
    source.text[source.start_byte(node)..source.start_byte(body)]
        .trim_end_matches([' ', '\t', '\r', '\n'])
        .to_string()
}
