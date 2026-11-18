//! One node of an executable body, in the pinned order (f2b04c92 tree-sitter.ts:7464-7745).

use super::super::{dependencies::type_annotations_enabled, ExtractorContext};
use ::shared::EdgeKind;
use ::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// `parent` is the walk's parent, absent at the body's root. Owned object literals, named callables and
    /// structures consume their own subtrees; everything else is captured, linked and recursed into, with every
    /// reference owned by the active scope.
    pub(crate) fn visit_body_node(&mut self, node: Node, parent: Option<Node>) {
        stack_guard!();
        let kind = node.kind();
        let language = self.extractor.language();
        // A function-like macro defined inside a body is still a macro (#1838).
        if matches!(language, Language::C | Language::Cpp) && kind == "preproc_function_def" {
            self.visit_node(node);
            return;
        }
        // Function bodies are walked here, not by the main visitor, so the capture fires in both walkers (#756).
        self.capture_fn_refs(node);
        // A named object literal in a body owns its function members, and so does `window.App = {…}` (#2300).
        if (kind == "variable_declarator" && self.extract_local_object(node))
            || (kind == "assignment_expression" && self.extract_assigned_object_owner(node, false))
        {
            return;
        }
        match kind {
            "macro_invocation" => self.extract_rust_route_macro(node),
            // The walk below still descends into the impl for its methods.
            "impl_item" => self.extract_rust_impl_item(node),
            // A CFML `include "x.cfm";` in a function body includes the template there, as it does at component
            // scope (#2651).
            "include_statement" if language == Language::Cfscript => self.extract_import(node),
            _ => {}
        }
        if self.extract_body_calls(node) {
            return;
        }
        if language == Language::Cpp {
            if kind == "declaration" {
                self.extract_cpp_stack_construction(node);
            }
            self.record_cpp_fn_ptr_bindings(node);
        }
        self.extract_static_member_ref(node, parent);
        // A member read that may run code, Dart's `x.area` getter (#2338).
        if let Some((name, syntax)) = self.extractor.hooks().member_read(node, parent, &self.walk_source()) {
            if self.node_stack.last().is_some_and(|id| !id.is_empty()) {
                self.add_ref(name, EdgeKind::References, syntax);
            }
        }
        if language == Language::Dart {
            self.extract_dart_body_type_ref(node);
        }
        // A local's annotated type is the enclosing function's dependency; the local gets no node (the data-flow
        // frontier), and the recursion below still walks its initializer.
        if kind == "variable_declarator" && type_annotations_enabled(language) {
            if let Some(owner) = self.node_stack.last().filter(|id| !id.is_empty()).cloned() {
                self.extract_variable_type_annotation_for(node, &owner);
            }
        }
        if self.extract_body_callable(node) {
            return;
        }
        if let Some(structure) = self.body_structure_kind(node) {
            self.extract_structure(node, structure);
            return;
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.visit_body_node(child, Some(node));
        }
    }
}
