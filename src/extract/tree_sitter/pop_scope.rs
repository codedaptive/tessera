//! Scope exit after a declaration's children or executable body.

use super::ExtractorContext;

impl ExtractorContext<'_> {
    pub fn pop_scope(&mut self) {
        self.node_stack.pop();
    }
}
