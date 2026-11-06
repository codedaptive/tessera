//! Member forms return only the executable roots their owner actually walked.

use super::{DispatchOutcome, ExtractorContext, MemberForm};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_data_member(&mut self, node: Node, form: MemberForm) -> DispatchOutcome {
        if matches!(form, MemberForm::FieldDeclaration) {
            return DispatchOutcome::StopAfterCapture { walked: self.extract_field(node) };
        }
        let mut walked = super::WalkedSyntaxIds::new();
        if let Some(index) = self.extract_property(node) {
            let bodies = if matches!(form, MemberForm::MethodClassifiedProperty) {
                node.child_by_field_name("value").into_iter().collect()
            } else {
                self.property_bodies(node)
            };
            let stack = self.node_stack.clone();
            self.push_scope(self.result.nodes[index].id.clone());
            for body in bodies {
                if matches!(form, MemberForm::PropertyDeclaration) {
                    self.extract_target_typed_new(Some(body), node.child_by_field_name("type"));
                }
                walked.insert(body.id());
                self.visit_function_body(body, "");
            }
            self.node_stack = stack;
        }
        DispatchOutcome::StopAfterCapture { walked }
    }
}
