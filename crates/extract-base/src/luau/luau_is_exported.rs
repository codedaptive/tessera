//! isExported, fork 4fdda779 languages/luau.ts:24-25.

use ::tree_sitter::Node;

/// Only an `export type` is exported: the node's own text starts with `export `.
pub(crate) fn luau_is_exported(node: Node, source: &str) -> bool {
    source.as_bytes()[node.start_byte()..].starts_with(b"export ")
}
