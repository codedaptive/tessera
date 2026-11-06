//! A class expression's head, `class Widget extends Base` (f2b04c92 tree-sitter.ts:470-472).

use ::tree_sitter::Node;

/// The source from the class to its body, trailing blanks removed.
pub(crate) fn class_expression_head(source: &str, node: Node, body: Node) -> String {
    source[node.start_byte()..body.start_byte()]
        .trim_end_matches([' ', '\t', '\r', '\n'])
        .to_string()
}
