//! A Pascal name written without parentheses (the fork's extractPascalParenlessName, tree-sitter.ts:9789-9874).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Does nothing: a bare name or member read (`if Ready then`, `X := A.B`) records no reference. A `None` `parent`
    /// marks a receiver's link.
    pub(crate) fn extract_pascal_parenless_name(&mut self, _name: Node, _parent: Option<Node>) {}
}
