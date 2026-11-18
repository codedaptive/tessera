//! Generic declarations mint direct bindings; only Rust executes the value field in this path.

use super::super::{docstring_for, extract_name, ExtractorContext, NodeExtra, WalkedSyntaxIds};
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_generic_variable(&mut self, node: Node) -> WalkedSyntaxIds {
        let mut walked = WalkedSyntaxIds::new();
        let rust = self.extractor.language() == Language::Rust;
        let owner = if rust {
            self.rust_item_owner(node)
        } else {
            None
        };
        let mut declared = None;
        for child in node
            .named_children(&mut node.walk())
            .filter(|n| matches!(n.kind(), "identifier" | "variable_declarator"))
        {
            let name = if child.kind() == "identifier" {
                self.walk_source().node_text(child).to_string()
            } else {
                extract_name(child, self)
            };
            if name.is_empty() || name == "<anonymous>" {
                continue;
            }
            let index = self.create_node(
                if self.extractor.metadata().is_const_in(node, &self.walk_source()) {
                    NodeKind::Constant
                } else {
                    NodeKind::Variable
                },
                &name,
                child,
                NodeExtra {
                    docstring: docstring_for(node, self),
                    is_exported: Some(
                        self.extractor
                            .metadata()
                            .is_exported(node, &self.walk_source())
                            .unwrap_or(false),
                    ),
                    qualified_name: owner.as_ref().map(|owner| format!("{owner}::{name}")),
                    ..Default::default()
                },
            );
            if node
                .child_by_field_name("name")
                .is_some_and(|n| self.layer.start_byte(n) == self.layer.start_byte(child))
            {
                declared = index;
            }
        }
        if rust {
            if let Some(value) = node.child_by_field_name("value") {
                let stack = self.node_stack.clone();
                if let Some(index) = declared {
                    self.push_scope(self.result.nodes[index].id.clone());
                }
                self.visit_function_body(value, "");
                self.node_stack = stack;
                if declared.is_some() {
                    walked.insert(value.id());
                }
            }
        }
        walked
    }
}
