//! A `string_lit`'s value: its `template_literal`, without the quote tokens around it.

use super::named_child_of_kind;
use ::tree_sitter::Node;

/// An empty string (`""`) parses as the two quote tokens with no `template_literal`, and gives `""`.
pub(crate) fn string_lit_value(node: Node, source: &str) -> String {
    named_child_of_kind(node, "template_literal")
        .map(|literal| source[literal.byte_range()].to_string())
        .unwrap_or_default()
}
