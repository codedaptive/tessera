//! Scope entry shared by default extraction and language hooks.

use super::ExtractorContext;

impl ExtractorContext<'_> {
    pub fn push_scope(&mut self, node_id: String) {
        self.node_stack.push(node_id);
    }
}
