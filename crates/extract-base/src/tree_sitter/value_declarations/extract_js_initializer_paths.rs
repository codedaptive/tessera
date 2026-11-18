//! Separately extracted object/store members suppress the whole initializer execution pass.

use super::{
    super::{ExtractedNodeIndex, ExtractorContext, WalkedSyntaxIds},
    find_initializer_returned_object::find_initializer_returned_object,
    find_pinia_setup_fn::find_pinia_setup_fn,
    find_rtk_endpoints_object::find_rtk_endpoints_object,
    find_vue_store_collection_objects::find_vue_store_collection_objects,
    object_has_inline_functions::object_has_inline_functions,
};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_js_initializer_paths(
        &mut self,
        value: Node,
        name: &str,
        index: Option<ExtractedNodeIndex>,
        exported: bool,
        walked: &mut WalkedSyntaxIds,
    ) {
        if let Some(object) = index.and_then(|_| self.owned_object_value(value)) {
            if let Some(index) = index {
                self.extract_object_members(
                    object,
                    &self.result.nodes[index].id.clone(),
                    true,
                    false,
                );
            }
            walked.insert(object.id());
            return;
        }
        let object = match value.kind() {
            "object" | "object_expression" => Some(value),
            "call_expression" => find_initializer_returned_object(value, 0),
            _ => None,
        };
        let extract_methods = (exported || self.is_exported_later(name))
            && object.is_some_and(object_has_inline_functions);
        let (rtk, pinia) = if value.kind() == "call_expression" {
            (
                find_rtk_endpoints_object(value, &self.walk_source()),
                find_pinia_setup_fn(value, &self.walk_source()),
            )
        } else {
            (None, None)
        };
        let mut collections = if matches!(value.kind(), "call_expression" | "new_expression") {
            find_vue_store_collection_objects(value, &self.walk_source())
        } else {
            Vec::new()
        };
        if !extract_methods
            && matches!(name, "actions" | "mutations" | "getters")
            && self.looks_like_vue_store_file()
        {
            collections.extend(object);
        }
        if !extract_methods && rtk.is_none() && pinia.is_none() && collections.is_empty() {
            let stack = self.node_stack.clone();
            if let Some(index) = index {
                self.push_scope(self.result.nodes[index].id.clone());
            }
            self.visit_function_body(value, "");
            self.node_stack = stack;
            if index.is_some() {
                walked.insert(value.id());
            }
        }
        if extract_methods {
            if let Some(object) = object {
                self.extract_object_literal_functions(object);
            }
        }
        if let Some(rtk) = rtk {
            self.extract_rtk_endpoints(rtk);
        }
        if let Some(pinia) = pinia {
            self.extract_pinia_setup_body(pinia);
        }
        for collection in collections {
            self.extract_object_literal_functions(collection);
        }
    }
}
