//! An initializer a hook walks under its active scope (f2b04c92 tree-sitter.ts:2240-2242).

use super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Records the root in the innermost hook frame, so that hook's fallback capture scan skips what was executed
    /// here, then always walks it: an explicit second walk records its calls again. Outside a hook frame the walk
    /// still runs but no root is recorded for the fallback scan.
    pub(crate) fn walk_initializer(&mut self, node: Node, function_id: &str) {
        if let Some(frame) = self.hook_frames.last_mut() {
            frame.walked.insert(node.id());
        }
        self.visit_function_body(node, function_id);
    }
}
