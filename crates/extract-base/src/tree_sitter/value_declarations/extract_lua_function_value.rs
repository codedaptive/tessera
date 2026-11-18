//! A function-valued Lua assignment is named by its binding, not its anonymous function syntax.

use super::super::{ExtractorContext, NodeExtra, WalkSource};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_lua_function_value(
        &mut self,
        node: Node,
        name: &str,
        receiver: Option<&str>,
        docstring: Option<String>,
    ) {
        // As-written text, sliced at parsed-text UTF-8 offsets: right where pre_parse keeps UTF-8 lengths.
        let source = WalkSource {
            text: if self.extractor.options().signature_as_written { self.source_as_written } else { self.source },
            layer: self.layer,
        };
        let Some(index) = self.create_node(
            if receiver.is_some() {
                NodeKind::Method
            } else {
                NodeKind::Function
            },
            name,
            node,
            NodeExtra {
                docstring,
                signature: self.extractor.metadata().signature(node, &source),
                qualified_name: receiver.map(|receiver| format!("{receiver}::{name}")),
                is_exported: if receiver.is_none() {
                    self.extractor.metadata().is_exported(node, &self.walk_source())
                } else {
                    None
                },
                ..Default::default()
            },
        ) else {
            return;
        };
        let stack = self.node_stack.clone();
        self.push_scope(self.result.nodes[index].id.clone());
        if let Some(body) = node.child_by_field_name(self.extractor.body_field()) {
            self.visit_function_body(body, "");
        }
        self.node_stack = stack;
    }
}
