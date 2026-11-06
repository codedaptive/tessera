//! Exact syntax roots already executed as code in one dispatch.

/// Native `tree_sitter::Node::id()` values of subtree roots already walked as executable code. Local to one
/// parse tree; a capture scan stops at these roots so their callbacks are not captured again under the parent.
pub(crate) type WalkedSyntaxIds = std::collections::HashSet<usize>;
