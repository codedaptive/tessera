//! Whether a node is the name a Pascal routine header declares (the fork's isPascalHeaderName, tree-sitter.ts:9911-9920).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Always false: no node is taken for a routine header's name, so every statement-level `exprDot` reaches
    /// `extract_pascal_parenless_call`.
    pub(crate) fn is_pascal_header_name(&self, _node: Node) -> bool {
        false
    }
}
