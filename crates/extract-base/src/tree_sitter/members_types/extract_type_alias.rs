//! Ordinary aliases continue declaration traversal; resolved aggregates consume their inner definition.

use super::c_alias_type_names::c_alias_type_names;
use super::super::{docstring_for, extract_name, ExtractorContext, NodeExtra};
use ::shared::{Language, NodeKind};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_type_alias(&mut self, node: Node) -> bool {
        let name = extract_name(node, self);
        if name == "<anonymous>" {
            return false;
        }
        let resolved = self.extractor.hooks().type_alias_kind(node, &self.walk_source());
        if let Some(
            kind @ (NodeKind::Struct | NodeKind::Union | NodeKind::Enum | NodeKind::Interface),
        ) = resolved
        {
            self.extract_resolved_alias(node, &name, kind);
            return true;
        }
        let rust = self.extractor.language() == Language::Rust;
        let Some(index) = self.create_node(
            NodeKind::TypeAlias,
            &name,
            node,
            NodeExtra {
                docstring: docstring_for(node, self),
                is_exported: self.extractor.metadata().is_exported(node, &self.walk_source()),
                visibility: if rust {
                    self.extractor.metadata().visibility_in(node, &self.walk_source())
                } else {
                    None
                },
                qualified_name: if rust {
                    self.rust_item_owner(node)
                        .map(|owner| format!("{owner}::{name}"))
                } else {
                    None
                },
                ..Default::default()
            },
        ) else {
            return false;
        };
        // A C, C++ or Objective-C alias references what it names, so a change to a struct reaches what holds the
        // alias.
        if matches!(self.extractor.language(), Language::C | Language::Cpp | Language::Objc) {
            let owner = self.result.nodes[index].id.clone();
            self.push_c_type_refs(c_alias_type_names(node, &name, &self.walk_source()), &owner);
        }
        if !super::super::dependencies::type_annotations_enabled(self.extractor.language()) {
            return false;
        }
        let owner = self.result.nodes[index].id.clone();
        if let Some(value) = node.child_by_field_name("value") {
            self.extract_type_refs_from_subtree_for(value, &owner);
            if matches!(
                self.extractor.language(),
                Language::Typescript | Language::Tsx | Language::Arkts
            ) {
                self.extract_ts_type_alias_members(value, index);
                self.extract_ts_tuple_contract_names(value, index);
            }
        } else {
            match self.extractor.language() {
                Language::Go => {
                    if let Some(ty) = node.child_by_field_name("type") {
                        self.extract_go_type_refs(ty, node, &owner, true);
                    }
                }
                Language::Dart => self.extract_dart_alias_refs(node, &owner),
                _ => {}
            }
        }
        false
    }
}
