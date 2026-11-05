//! A reference from the current semantic scope, positioned on its syntax rather than its target.

use super::ExtractorContext;
use crate::{extract::markup::bare_ref, shared::EdgeKind};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn add_ref(&mut self, name: String, kind: EdgeKind, syntax: Node) {
        let Some(from) = self.node_stack.last() else {
            return;
        };
        let (line, column) = self.position(syntax.start_position().row, syntax.start_byte());
        self.result
            .unresolved_references
            .push(bare_ref(from, name, kind, line, column));
    }
}
