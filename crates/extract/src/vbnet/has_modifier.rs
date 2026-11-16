//! VB keywords are case-insensitive, so a member's modifiers are matched in any case (languages/vbnet.ts:17-23).

use ::tree_sitter::Node;

/// Whether one of `node`'s `member_modifier` children is `keyword` in any case: `PUBLIC SHARED` is `Shared`.
pub(crate) fn has_modifier(node: Node, source: &str, keyword: &str) -> bool {
    let mut cursor = node.walk();
    let found = node
        .children(&mut cursor)
        .any(|child| child.kind() == "member_modifier" && source[child.byte_range()].eq_ignore_ascii_case(keyword));
    found
}
