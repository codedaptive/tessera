//! Instantiation and constructor calls of a C++ stack declaration in a body (f2b04c92 tree-sitter.ts:7531-7565).

use super::super::ExtractorContext;
use super::{cpp_stack_constructions, strip_cpp_template_args};
use ::shared::EdgeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// An initialized declaration instantiates its type, as `new T(...)` does. Each constructed object calls the
    /// constructor by its argument count (`ns::T::T/1`), so the resolver can pick the overload: a type is no callee.
    /// The declaration's children are still walked, so an argument's call keeps its own ref after these.
    pub(crate) fn extract_cpp_stack_construction(&mut self, node: Node) {
        let (instantiates, arities) = cpp_stack_constructions(node, &self.walk_source());
        if instantiates {
            self.extract_instantiation(node);
        }
        let Some(class_type) = node
            .child_by_field_name("type")
            .filter(|_| !arities.is_empty())
        else {
            return;
        };
        if self.node_stack.last().is_none_or(|id| id.is_empty()) {
            return;
        }
        let class_name = strip_cpp_template_args(self.walk_source().node_text(class_type));
        let Some(name) = class_name
            .split("::")
            .filter(|s| !s.is_empty())
            .last()
            .map(str::to_string)
        else {
            return;
        };
        for arity in arities {
            self.add_ref(
                format!("{class_name}::{name}/{arity}"),
                EdgeKind::Calls,
                node,
            );
        }
    }
}
