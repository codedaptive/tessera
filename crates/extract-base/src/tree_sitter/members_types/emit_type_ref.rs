//! Type-position references use their explicit declaration owner without changing traversal scope.

use super::super::ExtractorContext;
use crate::{extract::markup::bare_ref, shared::EdgeKind};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn emit_type_ref(&mut self, name: &str, syntax: Node, owner: &str) {
        if name.is_empty() || owner.is_empty() {
            return;
        }
        let (line, column) = self.position(syntax.start_position().row, syntax.start_byte());
        self.result.unresolved_references.push(bare_ref(
            owner,
            name.to_string(),
            EdgeKind::References,
            line,
            column,
        ));
    }
}
