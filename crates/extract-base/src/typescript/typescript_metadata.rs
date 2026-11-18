//! TypeScript's symbol metadata, fork 4fdda779 languages/typescript.ts:244-296.

use super::has_async_child::has_async_child;
use super::has_export_ancestor::has_export_ancestor;
use super::has_static_modifier::has_static_modifier;
use super::is_ambient_export::is_ambient_export;
use super::is_const_declaration::is_const_declaration;
use super::TypeScriptExtractor;
use crate::is_js_whitespace;
use crate::tree_sitter::MetadataHooks;
use ::shared::Visibility;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

impl MetadataHooks for TypeScriptExtractor {
    /// The parameters as written, then `: ` and the return type without its own leading `:` and whitespace.
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let mut signature = source[node.child_by_field_name("parameters")?.byte_range()].to_string();
        if let Some(result) = node.child_by_field_name("return_type") {
            let written = &source[result.byte_range()];
            signature.push_str(": ");
            signature.push_str(written.strip_prefix(':').map_or(written, |rest| rest.trim_start_matches(is_js_whitespace)));
        }
        Some(signature)
    }
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        node.children(&mut node.walk())
            .filter(|child| child.kind() == "accessibility_modifier")
            .find_map(|child| match &source[child.byte_range()] {
                "public" => Some(Visibility::Public),
                "private" => Some(Visibility::Private),
                "protected" => Some(Visibility::Protected),
                _ => None,
            })
    }
    fn is_exported(&self, node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        Some(has_export_ancestor(node) || is_ambient_export(node))
    }
    fn is_async(&self, node: Node) -> Option<bool> {
        Some(has_async_child(node))
    }
    fn is_static(&self, node: Node) -> Option<bool> {
        Some(has_static_modifier(node))
    }
    fn is_const(&self, node: Node) -> bool {
        is_const_declaration(node)
    }
}
