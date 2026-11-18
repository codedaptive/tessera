//! Optional symbol metadata, kept distinct from absent values (including false flags).

use super::WalkSource;
use ::shared::Visibility;
use ::tree_sitter::Node;

pub trait MetadataHooks {
    fn signature(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        None
    }
    fn visibility(&self, _node: Node) -> Option<Visibility> {
        None
    }
    fn visibility_in(&self, node: Node, _source: &WalkSource<'_>) -> Option<Visibility> {
        self.visibility(node)
    }
    fn is_static_in(&self, node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        self.is_static(node)
    }
    fn is_async_in(&self, node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        self.is_async(node)
    }
    fn is_const_in(&self, node: Node, _source: &WalkSource<'_>) -> bool {
        self.is_const(node)
    }
    fn is_abstract_in(&self, node: Node, _source: &WalkSource<'_>) -> bool {
        self.is_abstract(node)
    }
    fn is_exported(&self, _node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        None
    }
    fn is_async(&self, _node: Node) -> Option<bool> {
        None
    }
    fn is_static(&self, _node: Node) -> Option<bool> {
        None
    }
    fn is_abstract(&self, _node: Node) -> bool {
        false
    }
    fn is_const(&self, _node: Node) -> bool {
        false
    }
    fn return_type(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        None
    }
    fn modifiers(&self, _node: Node) -> Vec<String> {
        Vec::new()
    }
    fn decorators(&self, _node: Node, _source: &WalkSource<'_>) -> Option<Vec<String>> {
        None
    }
    fn type_parameters(&self, _node: Node, _source: &WalkSource<'_>) -> Option<Vec<String>> {
        None
    }
}

impl MetadataHooks for () {}
