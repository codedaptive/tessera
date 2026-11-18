//! Dart typedef references exclude the alias name, annotations and lexically declared type parameters.

use super::super::{execution::is_dart_type_name, ExtractorContext};
use super::dart_type_alias_name::dart_type_alias_name;
use ::tree_sitter::Node;
use std::collections::HashSet;
use crate::tree_sitter::WalkSource;

impl ExtractorContext<'_> {
    pub(crate) fn extract_dart_alias_refs(&mut self, node: Node, owner: &str) {
        let name = dart_type_alias_name(node);
        let scope = parameter_scope(node, &HashSet::new(), self.walk_source());
        for child in node.named_children(&mut node.walk()) {
            if child.kind() == "annotation" || Some(child) == name { continue; }
            walk(self, child, owner, &scope);
        }
    }
}

fn parameter_scope<'a>(node: Node, outer: &HashSet<&'a str>, source: WalkSource<'a>) -> HashSet<&'a str> {
    let mut scope = outer.clone();
    if let Some(params) = node.named_children(&mut node.walk()).find(|n| n.kind() == "type_parameters") {
        for param in params.named_children(&mut params.walk()).filter(|n| n.kind() == "type_parameter") {
            if let Some(name) = param.named_children(&mut param.walk()).find(|n| n.kind() == "type_identifier") { scope.insert(source.node_text(name)); }
        }
    }
    scope
}

fn walk(ctx: &mut ExtractorContext, node: Node, owner: &str, scope: &HashSet<&str>) {
    stack_guard!();
    if node.kind() == "type_identifier" {
        let name = ctx.walk_source().node_text(node);
        let parameter = scope.contains(name) && !node.prev_sibling().is_some_and(|n| n.kind() == ".");
        if !parameter && is_dart_type_name(node, &ctx.walk_source()) { ctx.emit_type_ref(name, node, owner); }
        return;
    }
    let inner = parameter_scope(node, scope, ctx.walk_source());
    for child in node.named_children(&mut node.walk()) { walk(ctx, child, owner, &inner); }
}
