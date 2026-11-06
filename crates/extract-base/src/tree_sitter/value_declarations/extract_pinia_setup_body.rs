//! Pinia setup actions are top-level function declarations and function-valued local declarators.

use super::super::ExtractorContext;
use crate::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_pinia_setup_body(&mut self, function: Node) {
        let Some(body) = function
            .child_by_field_name("body")
            .filter(|n| n.kind() == "statement_block")
        else {
            return;
        };
        for statement in body.named_children(&mut body.walk()) {
            if statement.kind() == "function_declaration" {
                self.extract_callable(statement, NodeKind::Function, None);
                continue;
            }
            if !self.extractor.variable_types().contains(&statement.kind()) {
                continue;
            }
            for decl in statement
                .named_children(&mut statement.walk())
                .filter(|n| n.kind() == "variable_declarator")
            {
                if let Some(function) = decl
                    .child_by_field_name("value")
                    .filter(|n| matches!(n.kind(), "arrow_function" | "function_expression"))
                {
                    self.extract_callable(function, NodeKind::Function, None);
                }
            }
        }
    }
}
