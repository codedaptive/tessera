//! JavaScript-family declarators preserve the source priority of patterns, functions, components and values.

use super::super::{
    docstring_for, initializer_signature, ExtractorContext, NodeExtra, WalkedSyntaxIds,
};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_js_variables(&mut self, node: Node) -> WalkedSyntaxIds {
        let mut walked = WalkedSyntaxIds::new();
        let exported = self
            .extractor
            .metadata()
            .is_exported(node, &self.walk_source())
            .unwrap_or(false);
        for child in node
            .named_children(&mut node.walk())
            .filter(|n| n.kind() == "variable_declarator")
        {
            let Some(name) = child.child_by_field_name("name") else {
                continue;
            };
            let value = child.child_by_field_name("value");
            if matches!(name.kind(), "object_pattern" | "array_pattern") {
                if name.kind() == "object_pattern"
                    && value.is_some_and(|n| n.kind() == "identifier")
                {
                    self.extract_rtk_hook_bindings(name, exported);
                }
                self.visit_function_body(child, "");
                continue;
            }
            if let Some(function) = value.filter(|n| {
                matches!(
                    n.kind(),
                    "arrow_function" | "function_expression" | "generator_function"
                )
            }) {
                self.extract_callable(function, NodeKind::Function, None);
                continue;
            }
            let name = self.walk_source().node_text(name);
            let extra = NodeExtra {
                docstring: docstring_for(node, self),
                signature: value.map(|n| initializer_signature(self.walk_source().node_text(n))),
                is_exported: Some(exported),
                ..Default::default()
            };
            if name.starts_with(|c: char| c.is_ascii_uppercase()) {
                if let Some(value) = value {
                    if let Some(inner) = super::super::react_component_hoc(value, &self.walk_source()) {
                        self.extract_react_component_node(name, child, inner, extra);
                        if inner.is_none() { walked.insert(value.id()); }
                        continue;
                    }
                }
            }
            let index = self.create_node(
                if self.extractor.metadata().is_const_in(node, &self.walk_source()) {
                    NodeKind::Constant
                } else {
                    NodeKind::Variable
                },
                name,
                child,
                extra,
            );
            if let Some(index) = index {
                self.extract_variable_type_annotation_for(
                    child,
                    &self.result.nodes[index].id.clone(),
                );
            }
            if let Some(value) = value {
                self.extract_js_initializer_paths(value, name, index, exported, &mut walked);
            }
        }
        walked
    }
}
