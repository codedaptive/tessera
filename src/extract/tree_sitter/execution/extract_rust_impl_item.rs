//! Rust `impl Trait for Type`, at module scope or in a body (f2b04c92 tree-sitter.ts:8201-8276).

use super::super::ExtractorContext;
use super::rust_impl_type_name;
use crate::shared::{EdgeKind, NodeKind};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Records an `implements` reference from the implementing type to the trait's full text (`std::fmt::Display`,
    /// `From<u32>` keep their spelling). An inherent `impl Type { … }` names no trait and records nothing. The type is
    /// found lexically for a bare name, among file-scope types only for a path (`crate::Local`): a fn-local item can
    /// never be named by a path.
    pub(crate) fn extract_rust_impl_item(&mut self, node: Node) {
        let Some(trait_node) = node.child_by_field_name("trait") else {
            return;
        };
        let type_field = node.child_by_field_name("type");
        let Some(type_name) = rust_impl_type_name(type_field, self.source) else {
            return;
        };
        let mut named = type_field;
        while let Some(wrapper) =
            named.filter(|n| matches!(n.kind(), "generic_type" | "reference_type"))
        {
            named = wrapper.child_by_field_name("type");
        }
        let is_path = named
            .is_some_and(|n| matches!(n.kind(), "scoped_type_identifier" | "scoped_identifier"));
        let Some(type_id) = self.find_type_in_scope(&type_name, is_path) else {
            return;
        };
        let (line, column) =
            self.position(trait_node.start_position().row, trait_node.start_byte());
        self.result
            .unresolved_references
            .push(crate::extract::markup::bare_ref(
                &type_id,
                self.source[trait_node.byte_range()].to_string(),
                EdgeKind::Implements,
                line,
                column,
            ));
    }

    /// The implementing type among this file's earlier struct, union, enum and class nodes: the impl's enclosing scope
    /// first (the fn, method or const whose body is walked, or the file), then each scope outward; within a scope the
    /// earliest-declared type wins. An inline `mod` mints no node, so its types belong to the file's scope. A path
    /// searches the file scope only.
    fn find_type_in_scope(&self, name: &str, is_path: bool) -> Option<String> {
        let candidates: Vec<&str> = self
            .result
            .nodes
            .iter()
            .filter(|n| {
                n.name == name
                    && matches!(
                        n.kind,
                        NodeKind::Struct | NodeKind::Union | NodeKind::Enum | NodeKind::Class
                    )
            })
            .map(|n| n.id.as_str())
            .collect();
        let innermost = if is_path { 1 } else { self.node_stack.len() };
        self.node_stack[..innermost.min(self.node_stack.len())]
            .iter()
            .rev()
            .find_map(|scope| {
                candidates
                    .iter()
                    .find(|id| self.type_parent_ids.get(**id) == Some(scope))
                    .map(|id| id.to_string())
            })
    }
}
