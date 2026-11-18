//! Lua targets and values are paired by their raw named-child index, including skipped target shapes.

use super::{
    super::{docstring_for, initializer_signature, ExtractorContext, NodeExtra},
    lua_assignment_target,
};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_lua_variables(&mut self, node: Node) {
        let assignment = node
            .named_children(&mut node.walk())
            .find(|n| n.kind() == "assignment_statement")
            .unwrap_or(node);
        let targets = assignment
            .named_children(&mut assignment.walk())
            .find(|n| n.kind() == "variable_list");
        let values = assignment
            .named_children(&mut assignment.walk())
            .find(|n| n.kind() == "expression_list");
        let Some(targets) = targets else {
            return;
        };
        for (i, target) in targets.named_children(&mut targets.walk()).enumerate() {
            let Some((name, receiver, full_name)) = lua_assignment_target(target, &self.walk_source())
            else {
                continue;
            };
            let value = values.and_then(|n| n.named_child(i));
            if let Some(function) = value.filter(|n| n.kind() == "function_definition") {
                self.extract_lua_function_value(
                    function,
                    &name,
                    receiver.as_deref(),
                    docstring_for(node, self),
                );
                continue;
            }
            if let Some(table) = value.filter(|n| n.kind() == "table_constructor") {
                self.extract_lua_table_functions(table, &full_name);
            }
            if receiver.is_some() || node.kind() == "assignment_statement" {
                continue;
            }
            self.create_node(
                if self.extractor.metadata().is_const_in(node, &self.walk_source()) {
                    NodeKind::Constant
                } else {
                    NodeKind::Variable
                },
                &name,
                target,
                NodeExtra {
                    docstring: docstring_for(node, self),
                    signature: value.map(|n| initializer_signature(self.walk_source().node_text(n))),
                    is_exported: Some(
                        self.extractor
                            .metadata()
                            .is_exported(node, &self.walk_source())
                            .unwrap_or(false),
                    ),
                    ..Default::default()
                },
            );
        }
    }
}
