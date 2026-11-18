//! Field declarators share outer metadata, but own their executable initializer roots.

use super::super::{docstring_for, ExtractorContext, NodeExtra, WalkedSyntaxIds};
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_field(&mut self, node: Node) -> WalkedSyntaxIds {
        let mut walked = WalkedSyntaxIds::new();
        let mut cursor = node.walk();
        let wrapper = node
            .named_children(&mut cursor)
            .find(|n| n.kind() == "variable_declaration");
        let mut declarators: Vec<_> = node
            .named_children(&mut cursor)
            .filter(|n| n.kind() == "variable_declarator")
            .collect();
        if declarators.is_empty() {
            if let Some(wrapper) = wrapper {
                declarators = wrapper
                    .named_children(&mut cursor)
                    .filter(|n| n.kind() == "variable_declarator")
                    .collect();
            }
        }
        let kind = if matches!(self.extractor.language(), Language::Java | Language::Csharp)
            && self.extractor.metadata().is_const_in(node, &self.walk_source())
        {
            NodeKind::Constant
        } else {
            NodeKind::Field
        };
        if declarators.is_empty() {
            let elements: Vec<_> = node
                .named_children(&mut cursor)
                .filter(|n| n.kind() == "property_element")
                .collect();
            if !elements.is_empty() {
                let ty = node.named_children(&mut cursor).find(|n| {
                    !matches!(
                        n.kind(),
                        "visibility_modifier"
                            | "static_modifier"
                            | "readonly_modifier"
                            | "property_element"
                            | "var_modifier"
                    )
                });
                for elem in elements {
                    let name = elem
                        .named_children(&mut cursor)
                        .find(|n| n.kind() == "variable_name")
                        .and_then(|n| n.named_children(&mut n.walk()).find(|n| n.kind() == "name"));
                    if let Some(name) = name {
                        let name = self.walk_source().node_text(name);
                        let signature = ty.map_or_else(
                            || format!("${name}"),
                            |ty| format!("{} ${name}", self.walk_source().node_text(ty)),
                        );
                        self.create_node(
                            NodeKind::Field,
                            name,
                            elem,
                            field_extra(self, node, Some(signature)),
                        );
                    }
                }
                return walked;
            }
            let name = node.child_by_field_name("name").or_else(|| {
                node.named_children(&mut cursor)
                    .find(|n| n.kind() == "identifier")
            });
            if let Some(name) = name {
                self.create_node(
                    kind,
                    &self.walk_source().node_text(name).to_string(),
                    node,
                    field_extra(self, node, None),
                );
            }
            return walked;
        }
        let ty = wrapper
            .unwrap_or(node)
            .named_children(&mut cursor)
            .find(|n| {
                !matches!(
                    n.kind(),
                    "modifiers"
                        | "modifier"
                        | "variable_declarator"
                        | "variable_declaration"
                        | "marker_annotation"
                        | "annotation"
                )
            });
        for decl in declarators {
            let name = decl.child_by_field_name("name").or_else(|| {
                decl.named_children(&mut cursor)
                    .find(|n| n.kind() == "identifier")
            });
            let Some(name) = name else {
                continue;
            };
            let name = self.walk_source().node_text(name);
            let signature = ty.map_or_else(
                || name.to_string(),
                |ty| format!("{} {name}", self.walk_source().node_text(ty)),
            );
            let Some(index) =
                self.create_node(kind, name, decl, field_extra(self, node, Some(signature)))
            else {
                continue;
            };
            self.extract_decorators(node, index);
            self.extract_type_annotations_for(node, &self.result.nodes[index].id.clone());
            let value = if matches!(
                self.extractor.language(),
                Language::Csharp | Language::Vbnet
            ) {
                Some(decl)
            } else {
                decl.child_by_field_name("value")
            };
            if let Some(value) = value {
                let stack = self.node_stack.clone();
                self.push_scope(self.result.nodes[index].id.clone());
                self.extract_target_typed_new(
                    decl.named_child(decl.named_child_count().saturating_sub(1)),
                    wrapper.and_then(|n| n.child_by_field_name("type")),
                );
                walked.insert(value.id());
                self.visit_function_body(value, "");
                self.node_stack = stack;
            }
        }
        walked
    }
}

fn field_extra(ctx: &ExtractorContext, node: Node, signature: Option<String>) -> NodeExtra {
    NodeExtra {
        docstring: docstring_for(node, ctx),
        signature,
        visibility: ctx.extractor.metadata().visibility_in(node, &ctx.walk_source()),
        is_static: Some(ctx.extractor.metadata().is_static_in(node, &ctx.walk_source()).unwrap_or(false)),
        ..Default::default()
    }
}
