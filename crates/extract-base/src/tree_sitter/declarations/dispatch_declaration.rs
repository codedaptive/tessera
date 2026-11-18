//! The declaration ladder of the main visitor, in source priority (f2b04c92 tree-sitter.ts:1579-2034).

use super::is_cpp_constructor_declaration;
use crate::tree_sitter::dependencies::{is_instantiation, is_vbnet_constructor_shaped_array_creation};
use crate::tree_sitter::DispatchOutcome;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::MemberForm;
use crate::tree_sitter::NodeExtra;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The first rung that claims `node` decides; the caller applies the outcome after the custom hook declined.
    pub(crate) fn dispatch_declaration(&mut self, node: Node) -> DispatchOutcome {
        if self.extractor.language() == Language::Cpp && is_cpp_constructor_declaration(node, &self.walk_source()) {
            self.extract_callable(node, NodeKind::Method, None);
            return DispatchOutcome::Stop;
        }
        if matches!(self.extractor.language(), Language::C | Language::Cpp) && node.kind() == "preproc_function_def" {
            self.extract_function_like_macro(node);
            return DispatchOutcome::Stop;
        }
        if self.visit_namespace(node) {
            return DispatchOutcome::Stop;
        }
        // Function-as-value capture is independent of the rungs below: its container types have no handler.
        self.capture_fn_refs(node);
        // `window.App = {…}`: the object's functions are the path's members, its whole subtree handled there.
        if node.kind() == "assignment_expression" && self.extract_assigned_object_owner(node, true) {
            return DispatchOutcome::Stop;
        }
        if let Some(outcome) = self.dispatch_type_declaration(node) {
            return outcome;
        }
        let e = self.extractor;
        let kind = node.kind();
        if e.property_types().contains(&kind) && self.inside_class() {
            return self.extract_data_member(node, MemberForm::PropertyDeclaration);
        }
        if e.field_types().contains(&kind) && self.inside_class() {
            return self.extract_data_member(node, MemberForm::FieldDeclaration);
        }
        if let Some(outcome) = self.dispatch_variable(node) {
            return outcome;
        }
        if e.language() == Language::Swift
            && matches!(kind, "property_declaration" | "protocol_property_declaration")
            && self.inside_class()
        {
            return self.extract_swift_member_property(node);
        }
        self.dispatch_expression(node)
    }

    /// A C/C++ function-like macro is a value, never a callee: a constant carrying the directive as its
    /// signature, which the resolver reads to refuse binding a macro call elsewhere (tree-sitter.ts:1590-1604).
    fn extract_function_like_macro(&mut self, node: Node) {
        if let Some(name) = node.child_by_field_name("name") {
            let name = self.walk_source().node_text(name).to_string();
            let extra = NodeExtra {
                signature: Some(self.walk_source().node_text(node).trim().to_string()),
                ..NodeExtra::default()
            };
            self.create_node(NodeKind::Constant, &name, node, extra);
        }
    }

    /// Imports, re-exports, calls and instantiations: each extracted, then its children walked, except an
    /// anonymous class body an instantiation consumed.
    fn dispatch_expression(&mut self, node: Node) -> DispatchOutcome {
        let e = self.extractor;
        let kind = node.kind();
        if e.import_types().contains(&kind) {
            self.extract_import(node);
        } else if self.is_re_export(node) {
            let before = self.result.nodes.len();
            self.extract_import(node);
            self.re_export_imports += self.result.nodes.len() - before;
            if !self.node_stack.is_empty() {
                self.emit_re_export_refs(node);
            }
        } else if let Some(exported) = self.vue_store_export(node) {
            // A Vuex module's collection methods are extracted one by one, so the subtree is done.
            if let Some(config) = exported.filter(|v| matches!(v.kind(), "object" | "object_expression")) {
                self.extract_store_collection_methods(config);
                return DispatchOutcome::Stop;
            }
        } else if e.call_types().contains(&kind) {
            self.extract_call(node);
        } else if e.language() == Language::Kotlin && kind == "infix_expression" {
            self.extract_kotlin_infix_call(node);
        } else if is_instantiation(kind, e) || is_vbnet_constructor_shaped_array_creation(node, e.language()) {
            self.extract_instantiation(node);
            if self.extract_anonymous_class(node) {
                return DispatchOutcome::Stop;
            }
        } else if kind == "impl_item" {
            self.extract_rust_impl_item(node);
        }
        DispatchOutcome::ContinueChildren
    }

    /// The exported value of a TS/JS `export default` in a file that looks like a Vue store, or `None` when the
    /// rung does not apply (tree-sitter.ts:1980-1990).
    fn vue_store_export<'t>(&self, node: Node<'t>) -> Option<Option<Node<'t>>> {
        let ts_js = matches!(
            self.extractor.language(),
            Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx
        );
        (node.kind() == "export_statement" && ts_js && self.looks_like_vue_store_file())
            .then(|| node.child_by_field_name("value"))
    }

    /// `export … from './y'` in the TS/JS family and ArkTS: a dependency on the module, like an import
    /// (tree-sitter.ts:1959-1971).
    fn is_re_export(&self, node: Node) -> bool {
        node.kind() == "export_statement"
            && matches!(
                self.extractor.language(),
                Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx | Language::Arkts
            )
            && node.child_by_field_name("source").is_some()
    }
}
