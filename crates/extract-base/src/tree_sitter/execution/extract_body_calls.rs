//! Calls, constructions, Kotlin infix calls and hook-named bare calls in a body (f2b04c92 tree-sitter.ts:7499-7529).

use super::super::dependencies::{is_instantiation, is_vbnet_constructor_shaped_array_creation};
use super::super::ExtractorContext;
use ::shared::EdgeKind;
use ::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Links what `node` calls or constructs. True when a construction's anonymous class body (`new T() { … }`) was
    /// extracted as a class, which walks that body itself.
    pub(crate) fn extract_body_calls(&mut self, node: Node) -> bool {
        let extractor = self.extractor;
        let kind = node.kind();
        if extractor.call_types().contains(&kind) {
            self.extract_call(node);
        } else if is_instantiation(kind, extractor)
            || is_vbnet_constructor_shaped_array_creation(node, extractor.language())
        {
            self.extract_instantiation(node);
            return self.extract_anonymous_class(node);
        } else if extractor.language() == Language::Kotlin && kind == "infix_expression" {
            self.extract_kotlin_infix_call(node);
        } else if let Some(name) = extractor.hooks().bare_call(node, &self.walk_source()) {
            if self.node_stack.last().is_some_and(|id| !id.is_empty()) {
                self.add_ref(name, EdgeKind::Calls, node);
            }
        }
        false
    }
}
