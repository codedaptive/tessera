//! Aggregate aliases create the outer symbol before inheritance and inner members.

use super::super::{docstring_for, ExtractorContext, NodeExtra};
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_resolved_alias(&mut self, node: Node, name: &str, kind: NodeKind) {
        let output_kind = if kind == NodeKind::Interface {
            self.extractor.options().interface_kind.unwrap_or(kind)
        } else {
            kind
        };
        let Some(index) = self.create_node(
            output_kind,
            name,
            node,
            NodeExtra {
                docstring: docstring_for(node, self),
                is_exported: self.extractor.metadata().is_exported(node, &self.walk_source()),
                ..Default::default()
            },
        ) else {
            return;
        };
        let owner = self.result.nodes[index].id.clone();
        let inner = match kind {
            NodeKind::Enum => node
                .named_children(&mut node.walk())
                .find(|n| self.extractor.enum_types().contains(&n.kind())),
            NodeKind::Interface => node.child_by_field_name("type"),
            _ => node.child_by_field_name("type").or_else(|| {
                node.named_children(&mut node.walk()).find(|n| {
                    if kind == NodeKind::Union {
                        self.extractor.union_types().contains(&n.kind())
                    } else {
                        self.extractor.struct_types().contains(&n.kind())
                    }
                })
            }),
        };
        let Some(inner) = inner else {
            return;
        };
        self.extract_inheritance_for(inner, &owner);
        if kind == NodeKind::Interface {
            if self.extractor.language() == Language::Go {
                self.extract_go_interface_methods(inner, &owner, node);
            }
            return;
        }
        if kind != NodeKind::Enum {
            self.extract_c_member_type_refs(inner, index);
        }
        let stack = self.node_stack.clone();
        self.push_scope(owner.clone());
        if self.extractor.language() == Language::Go {
            self.extract_go_struct_field_refs(node, &owner);
        }
        let body = if kind == NodeKind::Enum {
            self.extractor
                .hooks()
                .resolve_body(inner, self.extractor.body_field())
                .or_else(|| inner.child_by_field_name(self.extractor.body_field()))
        } else {
            Some(
                inner
                    .child_by_field_name(self.extractor.body_field())
                    .unwrap_or(inner),
            )
        };
        if let Some(body) = body {
            for child in body.named_children(&mut body.walk()) {
                if kind == NodeKind::Enum
                    && self.extractor.enum_member_types().contains(&child.kind())
                {
                    self.extract_enum_members(child);
                } else {
                    self.visit_node(child);
                }
            }
        }
        self.node_stack = stack;
    }
}
