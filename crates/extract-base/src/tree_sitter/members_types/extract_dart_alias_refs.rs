//! Dart typedef references exclude the alias name, annotations and lexically declared type parameters.

use super::super::{execution::is_dart_type_name, ExtractorContext};
use ::tree_sitter::Node;
use std::collections::HashSet;

impl ExtractorContext<'_> {
    pub(crate) fn extract_dart_alias_refs(&mut self, node: Node, owner: &str) {
        let mut name = None;
        for child in node.children(&mut node.walk()) {
            if matches!(child.kind(), "=" | "type_parameters" | "formal_parameter_list") { break; }
            if child.kind() == "type_identifier" { name = Some(child); }
        }
        let scope = parameter_scope(node, &HashSet::new(), self.source);
        for child in node.named_children(&mut node.walk()) {
            if child.kind() == "annotation" || Some(child) == name { continue; }
            walk(self, child, owner, &scope);
        }
    }
}

fn parameter_scope<'a>(node: Node, outer: &HashSet<&'a str>, source: &'a str) -> HashSet<&'a str> {
    let mut scope = outer.clone();
    if let Some(params) = node.named_children(&mut node.walk()).find(|n| n.kind() == "type_parameters") {
        for param in params.named_children(&mut params.walk()).filter(|n| n.kind() == "type_parameter") {
            if let Some(name) = param.named_children(&mut param.walk()).find(|n| n.kind() == "type_identifier") { scope.insert(&source[name.byte_range()]); }
        }
    }
    scope
}

fn walk(ctx: &mut ExtractorContext, node: Node, owner: &str, scope: &HashSet<&str>) {
    stack_guard!();
    if node.kind() == "type_identifier" {
        let name = &ctx.source[node.byte_range()];
        let parameter = scope.contains(name) && !node.prev_sibling().is_some_and(|n| n.kind() == ".");
        if !parameter && is_dart_type_name(node, ctx.source) { ctx.emit_type_ref(name, node, owner); }
        return;
    }
    let inner = parameter_scope(node, scope, ctx.source);
    for child in node.named_children(&mut node.walk()) { walk(ctx, child, owner, &inner); }
}
