//! Exported initializer and store collections expose function-valued pairs and method shorthand.

use super::super::ExtractorContext;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_object_literal_functions(&mut self, object: Node) {
        for member in object.named_children(&mut object.walk()) {
            match member.kind() {
                "method_definition" => {
                    if let Some(key) = member.child_by_field_name("name") {
                        self.extract_callable(member, NodeKind::Function, Some(key));
                    }
                }
                "pair" => {
                    let (Some(key), Some(value)) = (
                        member.child_by_field_name("key"),
                        member.child_by_field_name("value"),
                    ) else {
                        continue;
                    };
                    if matches!(value.kind(), "arrow_function" | "function_expression") {
                        self.extract_callable(value, NodeKind::Function, Some(key));
                        continue;
                    }
                    if value.kind() != "call_expression" { continue; }
                    if let Some(function) = value.child_by_field_name("arguments").and_then(|n| n.named_child(0)) {
                        if let Some(bound) = super::super::execution::curried_wrapper_bound_name(function, &self.walk_source(), self.extractor.language()) {
                            self.extract_callable(function, NodeKind::Function, Some(bound));
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
