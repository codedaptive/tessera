//! cobol.ts:52-54 `endLineOf`: a syntax node's one-based last line.

use ::tree_sitter::Node;

pub(crate) fn end_line_of(node: Node) -> u32 {
    u32::try_from(node.end_position().row + 1).unwrap_or(u32::MAX)
}
