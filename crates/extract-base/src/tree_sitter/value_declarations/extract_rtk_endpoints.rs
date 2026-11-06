//! RTK builder dispatches become endpoint functions, spanning their handler or config-only call.

use super::{
    super::{ExtractorContext, NodeExtra},
    rtk_endpoint_handler::rtk_endpoint_handler,
};
use crate::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_rtk_endpoints(&mut self, object: Node) {
        for member in object
            .named_children(&mut object.walk())
            .filter(|n| n.kind() == "pair")
        {
            let (Some(key), Some(value)) = (
                member.child_by_field_name("key"),
                member
                    .child_by_field_name("value")
                    .filter(|n| n.kind() == "call_expression"),
            ) else {
                continue;
            };
            let Some(callee) = value
                .child_by_field_name("function")
                .filter(|n| n.kind() == "member_expression")
            else {
                continue;
            };
            let method = &self.source[callee
                .child_by_field_name("property")
                .unwrap_or(callee)
                .byte_range()];
            if !matches!(method, "query" | "mutation" | "infiniteQuery") {
                continue;
            }
            if let Some(handler) = rtk_endpoint_handler(value, self.source) {
                self.extract_callable(handler, NodeKind::Function, Some(key));
                continue;
            }
            let name = self.source[key.byte_range()]
                .trim_start_matches(['\'', '"', '`'])
                .trim_end_matches(['\'', '"', '`']);
            let Some(index) = self.create_node(
                NodeKind::Function,
                name,
                value,
                NodeExtra {
                    signature: Some(String::from_utf16_lossy(
                        &self.source[value.byte_range()]
                            .encode_utf16()
                            .take(80)
                            .collect::<Vec<_>>(),
                    )),
                    ..Default::default()
                },
            ) else {
                continue;
            };
            let stack = self.node_stack.clone();
            self.push_scope(self.result.nodes[index].id.clone());
            self.visit_function_body(value, "");
            self.node_stack = stack;
        }
    }
}
