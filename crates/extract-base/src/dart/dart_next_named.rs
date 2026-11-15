//! dartNextNamed, fork 4fdda779 languages/dart.ts:158-163.

use ::tree_sitter::Node;

/// The named sibling after `node`, past any comments (the grammar keeps a comment as a sibling of a chain).
pub(super) fn dart_next_named(node: Node) -> Option<Node> {
    let mut next = node.next_named_sibling();
    while let Some(n) = next.filter(|n| matches!(n.kind(), "comment" | "documentation_comment")) {
        next = n.next_named_sibling();
    }
    next
}
