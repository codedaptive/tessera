//! cobol.ts:62-64 `currentScope`: the innermost open scope's node ID.

use ::extract_base::tree_sitter::ExtractorContext;

/// The top of the scope stack; the walk opens it with the file node, so it is empty only on an empty stack.
pub(crate) fn current_scope(ctx: &ExtractorContext) -> String {
    ctx.node_stack.last().cloned().unwrap_or_default()
}
