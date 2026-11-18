//! Extends and implements references from a declaration's supertype clauses (f2b04c92 tree-sitter.ts
//! extractInheritance 7750-8170; the Objective-C and CFML branches at 4fdda779).

use super::super::execution::{inheritance_links, is_dart_type_name, vbnet_supertype_links};
use super::super::{named_children, strip_quotes, ExtractorContext};
use crate::is_js_whitespace;
use crate::markup::bare_ref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

impl ExtractorContext<'_> {
    /// Every supertype `node` writes, as references from `owner_id` in source order, positioned on each supertype.
    /// The owner is the caller's choice; this pushes no scope. A Dart extension's `on` type is a dependency, not a
    /// supertype (#2327). Containers (Go's `field_declaration_list`, TS's `class_heritage`) are read through. An
    /// Objective-C `@interface` reads only its superclass and protocols; a CFML `component` (or `interface`) also its
    /// `extends` and `implements` attributes.
    pub(crate) fn extract_inheritance_for(&mut self, node: Node, owner_id: &str) {
        stack_guard!();
        if node.kind() == "class_interface" {
            for (name, kind, at) in class_interface_links(node, &self.walk_source()) {
                self.link_from(owner_id, name, kind, at);
            }
            return;
        }
        let language = self.extractor.language();
        if language == Language::Dart && node.kind() == "extension_declaration" {
            let mut cursor = node.walk();
            let on_types: Vec<Node> = node.children_by_field_name("class", &mut cursor).collect();
            for on_type in on_types {
                self.link_dart_types(on_type, owner_id);
            }
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            for (name, kind, at) in inheritance_links(node.kind(), child, &self.walk_source(), language) {
                self.link_from(owner_id, name, kind, at);
            }
            if language == Language::Vbnet {
                for (name, kind, at) in vbnet_supertype_links(child, &self.walk_source()) {
                    self.link_from(owner_id, name, kind, at);
                }
            }
            if matches!(child.kind(), "field_declaration_list" | "class_heritage") {
                self.extract_inheritance_for(child, owner_id);
            }
            for (name, kind, at) in component_attribute_links(node.kind(), child, &self.walk_source()) {
                self.link_from(owner_id, name, kind, at);
            }
        }
    }

    /// The same references from the active scope's owner.
    pub fn extract_inheritance(&mut self, node: Node) {
        let Some(owner) = self.node_stack.last().cloned() else {
            return;
        };
        self.extract_inheritance_for(node, &owner);
    }

    /// Every type a Dart type subtree names (languages/dart.ts pushDartTypeRefs 22-44).
    pub(crate) fn link_dart_types(&mut self, node: Node, owner_id: &str) {
        if node.kind() == "type_identifier" {
            if is_dart_type_name(node, &self.walk_source()) {
                self.link_from(
                    owner_id,
                    self.walk_source().node_text(node).to_string(),
                    EdgeKind::References,
                    node,
                );
            }
            return;
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.link_dart_types(child, owner_id);
        }
    }

    fn link_from(&mut self, owner_id: &str, name: String, kind: EdgeKind, at: Node) {
        let (line, column) = self.position(self.layer.start_position(at).row, self.layer.start_byte(at));
        self.result
            .unresolved_references
            .push(bare_ref(owner_id, name, kind, line, column));
    }
}

/// Objective-C `@interface MyClass : NSObject <ProtoA, ProtoB>` (4fdda779 tree-sitter.ts:7928-7962): the `superclass`
/// field extends, and each protocol in a `parameterized_arguments` list, by its first type identifier or identifier,
/// is implemented.
fn class_interface_links<'tree>(node: Node<'tree>, source: &WalkSource<'_>) -> Vec<(String, EdgeKind, Node<'tree>)> {
    let text = |n: Node| source.node_text(n).to_string();
    let superclass = node.child_by_field_name("superclass").map(|s| (text(s), EdgeKind::Extends, s));
    let protocols = named_children(node)
        .into_iter()
        .filter(|list| list.kind() == "parameterized_arguments")
        .flat_map(named_children)
        .filter_map(|type_name| {
            named_children(type_name).into_iter().find(|c| matches!(c.kind(), "type_identifier" | "identifier"))
        })
        .map(|protocol| (text(protocol), EdgeKind::Implements, protocol));
    superclass.into_iter().chain(protocols).collect()
}

/// CFML `component extends="Base" implements="IFoo,IBar" { … }`, and `interface extends="IBase" { … }`, which the
/// grammar also reads as a `component` (4fdda779 tree-sitter.ts:8354-8380). Attributes are generic `label=value`
/// pairs, told apart by the label in any case. The value loses one quote at each end; `extends` names one supertype,
/// `implements` a comma-separated list; each name is trimmed, an empty one dropped, and positioned at the value.
fn component_attribute_links<'tree>(
    parent_kind: &str,
    child: Node<'tree>,
    source: &WalkSource<'_>,
) -> Vec<(String, EdgeKind, Node<'tree>)> {
    if parent_kind != "component" || child.kind() != "component_attribute" {
        return Vec::new();
    }
    let parts = named_children(child);
    let label = parts.iter().find(|c| c.kind() == "identifier");
    let value = parts.iter().find(|c| c.kind() != "identifier");
    let (Some(label), Some(&value)) = (label, value) else {
        return Vec::new();
    };
    let kind = match source.node_text(*label).to_lowercase().as_str() {
        "extends" => EdgeKind::Extends,
        "implements" => EdgeKind::Implements,
        _ => return Vec::new(),
    };
    let written = strip_quotes(source.node_text(value));
    let names: Vec<&str> = match kind {
        EdgeKind::Implements => written.split(',').collect(),
        _ => vec![written],
    };
    names
        .into_iter()
        .map(|name| name.trim_matches(is_js_whitespace))
        .filter(|name| !name.is_empty())
        .map(|name| (name.to_string(), kind, value))
        .collect()
}
