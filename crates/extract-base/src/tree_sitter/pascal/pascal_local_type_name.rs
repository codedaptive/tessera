//! The declared type of a Pascal local (tree-sitter.ts:9402-9406).

use super::super::ExtractorContext;
use super::PASCAL_ROUTINE_TYPE;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// `PASCAL_ROUTINE_TYPE` for a routine type written out (a `type` whose first named child is a `declProcRef`),
    /// else the class or record name `pascal_type_name` reads.
    pub(crate) fn pascal_local_type_name(&self, declared: Option<Node>) -> Option<String> {
        let routine_type = declared
            .filter(|t| t.kind() == "type")
            .and_then(|t| t.named_child(0))
            .is_some_and(|first| first.kind() == "declProcRef");
        if routine_type {
            return Some(PASCAL_ROUTINE_TYPE.to_string());
        }
        self.pascal_type_name(declared)
    }
}
