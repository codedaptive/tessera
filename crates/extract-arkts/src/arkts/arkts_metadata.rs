//! ArkTS's symbol metadata: its decorator names as modifiers (fork 4fdda779 src/extraction/languages/arkts.ts:118-127),
//! then TypeScript's metadata, every other hook forwarded, since a hook left to the trait default would drop
//! TypeScript's. `modifiers_in` replaces `modifiers` rather than chaining it: the fork's
//! TypeScript has no `extractModifiers`, so ArkTS's is the only one.

use super::collect_decorator_names::collect_decorator_names;
use super::ArktsExtractor;
use ::extract_base::tree_sitter::{MetadataHooks, WalkSource};
use ::shared::Visibility;
use ::tree_sitter::Node;

/// The declarations whose decorators are surfaced (arkts.ts:31-37).
const DECORATED_MEMBER_TYPES: [&str; 4] =
    ["struct_declaration", "public_field_definition", "method_definition", "function_declaration"];

impl MetadataHooks for ArktsExtractor {
    fn modifiers_in(&self, node: Node, source: &WalkSource<'_>) -> Vec<String> {
        if !DECORATED_MEMBER_TYPES.contains(&node.kind()) {
            return Vec::new();
        }
        collect_decorator_names(node, source)
    }
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        self.inner.signature(node, source)
    }
    fn visibility(&self, node: Node) -> Option<Visibility> {
        self.inner.visibility(node)
    }
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        self.inner.visibility_in(node, source)
    }
    fn is_static_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        self.inner.is_static_in(node, source)
    }
    fn is_async_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        self.inner.is_async_in(node, source)
    }
    fn is_const_in(&self, node: Node, source: &WalkSource<'_>) -> bool {
        self.inner.is_const_in(node, source)
    }
    fn is_abstract_in(&self, node: Node, source: &WalkSource<'_>) -> bool {
        self.inner.is_abstract_in(node, source)
    }
    fn is_exported(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        self.inner.is_exported(node, source)
    }
    fn is_async(&self, node: Node) -> Option<bool> {
        self.inner.is_async(node)
    }
    fn is_static(&self, node: Node) -> Option<bool> {
        self.inner.is_static(node)
    }
    fn is_abstract(&self, node: Node) -> bool {
        self.inner.is_abstract(node)
    }
    fn is_const(&self, node: Node) -> bool {
        self.inner.is_const(node)
    }
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        self.inner.return_type(node, source)
    }
    fn decorators(&self, node: Node, source: &WalkSource<'_>) -> Option<Vec<String>> {
        self.inner.decorators(node, source)
    }
    fn type_parameters(&self, node: Node, source: &WalkSource<'_>) -> Option<Vec<String>> {
        self.inner.type_parameters(node, source)
    }
}
