//! Rust defaults to private; the async flag checks direct children, not modifier descendants.

use super::{extract_rust_return_type::extract_rust_return_type, RustExtractor};
use crate::extract::tree_sitter::MetadataHooks;
use crate::shared::Visibility;
use ::tree_sitter::Node;

impl MetadataHooks for RustExtractor {
    fn signature(&self, node: Node, source: &str) -> Option<String> {
        let mut signature = source[node.child_by_field_name("parameters")?.byte_range()].to_string();
        if let Some(result) = node.child_by_field_name("return_type") {
            signature.push_str(" -> ");
            signature.push_str(&source[result.byte_range()]);
        }
        Some(signature)
    }
    fn visibility_in(&self, node: Node, source: &str) -> Option<Visibility> {
        Some(match node.children(&mut node.walk()).find(|child| child.kind() == "visibility_modifier") {
            Some(modifier) if source[modifier.byte_range()].contains("pub") => Visibility::Public,
            _ => Visibility::Private,
        })
    }
    fn is_async_in(&self, node: Node, _source: &str) -> Option<bool> {
        Some(node.children(&mut node.walk()).any(|child| child.kind() == "async"))
    }
    fn return_type(&self, node: Node, source: &str) -> Option<String> {
        extract_rust_return_type(node, source)
    }
}
