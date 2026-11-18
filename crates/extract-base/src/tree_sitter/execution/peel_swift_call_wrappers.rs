//! A Swift callee or receiver without its call wrappers (f2b04c92 tree-sitter.ts:520-528).

use super::swift_wrapped_operand;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Strips `try`, `await` and prefix operators off `node`, down to the expression they wrap.
pub(crate) fn peel_swift_call_wrappers<'tree>(node: Node<'tree>, source: &WalkSource<'_>) -> Node<'tree> {
    let mut cur = node;
    while let Some(inner) = swift_wrapped_operand(cur, source) {
        cur = inner;
    }
    cur
}
