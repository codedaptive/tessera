//! Function and method scopes share body traversal, with receiver ownership preserved.

use super::{execution::commonjs_export_name, extract_name, is_owned_object_kind, symbol_metadata, ExtractorContext};
use crate::markup::contains_edge;
use ::shared::{Language, NodeKind};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// `owned_key` names an owned object member (f2b04c92 `nameOverride`). Otherwise use the syntax name,
    /// falling back for anonymous function values to a variable declarator or CommonJS export assignment.
    pub fn extract_callable(&mut self, node: Node, mut kind: NodeKind, owned_key: Option<Node>) {
        let extractor = self.extractor;
        let body = extractor
            .hooks()
            .resolve_body(node, extractor.body_field())
            .or_else(|| node.child_by_field_name(extractor.body_field()));
        let receiver = extractor.hooks().receiver_type(node, &self.walk_source());
        if receiver.is_some() {
            kind = NodeKind::Method;
        }
        if kind == NodeKind::Method
            && !self.inside_class()
            && !extractor.options().methods_are_top_level
            && receiver.is_none()
        {
            if node
                .parent()
                .is_some_and(|p| is_owned_object_kind(p.kind()))
            {
                self.visit_parameter_defaults(node, body);
                if let Some(body) = body {
                    self.visit_function_body(body, "");
                }
                return;
            }
            kind = NodeKind::Function;
        }
        let (name, commonjs_export) = match owned_key {
            Some(key) => (object_key_name(self.walk_source().node_text(key)), false),
            None => binding_name(node, self),
        };
        // Only the function path drops an unnamed callable; a method keeps `<anonymous>`
        // (tree-sitter.ts:2339, 2791-2835).
        if name == "<anonymous>" && kind == NodeKind::Function {
            self.visit_parameter_defaults(node, body);
            if let Some(body) = body {
                self.visit_function_body(body, "");
            }
            return;
        }
        if extractor.hooks().misparsed_function(&name, node, &self.walk_source()) {
            if let Some(body) = body {
                self.visit_function_body(body, "");
            }
            return;
        }
        let mut extra = symbol_metadata(node, kind, self);
        if commonjs_export {
            extra.is_exported = Some(true);
        }
        extra.qualified_name = receiver
            .as_ref()
            .map(|receiver| self.compose_receiver_qualified_name(receiver, &name));
        let Some(index) = self.create_node(kind, &name, node, extra) else {
            return;
        };
        let id = self.result.nodes[index].id.clone();
        if !self.inside_class() {
            if let Some(owner) = receiver.and_then(|receiver| receiver_owner(node, &receiver, self)) {
                self.result.edges.push(contains_edge(&owner, &id));
            }
        }
        self.push_scope(id.clone());
        self.extract_type_annotations(node);
        self.extract_decorators(node, index);
        self.visit_parameter_defaults(node, body);
        if let Some(body) = body {
            self.visit_function_body(body, &id);
        }
        self.pop_scope();
    }
}

/// Rust ownership shares the impl trait-edge lookup; other languages match the receiver among extracted types.
fn receiver_owner(node: Node, receiver: &str, ctx: &ExtractorContext) -> Option<String> {
    if ctx.extractor.language() == Language::Rust {
        let mut parent = node.parent();
        while let Some(ancestor) = parent {
            if ancestor.kind() == "impl_item" {
                return ctx.find_type_in_scope(ancestor);
            }
            parent = ancestor.parent();
        }
        return None;
    }
    ctx.result.nodes.iter().find(|node| {
        node.name == receiver && matches!(node.kind,
            NodeKind::Class | NodeKind::Struct | NodeKind::Union | NodeKind::Enum | NodeKind::Trait)
    }).map(|node| node.id.clone())
}

/// An anonymous function value is named by what binds it: its variable declarator, or the property a
/// CommonJS export assignment (`exports.getItems = async () => {…}`) binds it to, which also exports it
/// (f2b04c92 tree-sitter.ts:2307-2337). The flag is true only for the export assignment.
fn binding_name(node: Node, ctx: &ExtractorContext) -> (String, bool) {
    let name = extract_name(node, ctx);
    let function_value = matches!(node.kind(), "arrow_function" | "function_expression" | "generator_function");
    let Some(parent) = node.parent().filter(|_| name == "<anonymous>" && function_value) else {
        return (name, false);
    };
    match parent.kind() {
        "variable_declarator" => parent
            .child_by_field_name("name")
            .map_or((name, false), |binding| (ctx.walk_source().node_text(binding).to_string(), false)),
        "assignment_expression" => {
            commonjs_export_name(parent, node, &ctx.walk_source(), ctx.extractor.language())
                .map_or((name, false), |export| (export, true))
        }
        _ => (name, false),
    }
}

/// Property-key text with one surrounding quote stripped from each end (f2b04c92 `objectKeyName`).
fn object_key_name(key: &str) -> String {
    let quotes = ['\'', '"', '`'];
    let key = key.strip_prefix(quotes).unwrap_or(key);
    key.strip_suffix(quotes).unwrap_or(key).to_string()
}
