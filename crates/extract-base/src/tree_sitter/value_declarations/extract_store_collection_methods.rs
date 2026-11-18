//! Vue module default-export configs expose collection functions at the enclosing scope.

use super::{super::ExtractorContext, store_collection_objects::store_collection_objects};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_store_collection_methods(&mut self, config: Node) {
        for object in store_collection_objects(config, &self.walk_source()) {
            self.extract_object_literal_functions(object);
        }
    }
}
