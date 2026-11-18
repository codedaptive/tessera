//! cobol.ts:51-53 `endLineOf`: a syntax node's one-based last line.

use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

pub(crate) fn end_line_of(node: Node, source: &WalkSource<'_>) -> u32 {
    u32::try_from(source.end_position(node).row + 1).unwrap_or(u32::MAX)
}
