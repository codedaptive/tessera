//! ArkTS's walker hooks: the build()-DSL call shapes (fork 4fdda779 tree-sitter.ts:5742-5910) first, then
//! TypeScript's hooks, every one forwarded, since a hook left to the trait default would drop TypeScript's.

use super::arkui_call::arkui_call;
use super::ArktsExtractor;
use ::extract_base::tree_sitter::{ExtractorContext, ImportHookOutcome, LanguageHooks, WalkSource};
use ::shared::NodeKind;
use ::tree_sitter::Node;
use std::borrow::Cow;

impl LanguageHooks for ArktsExtractor {
    fn extract_call(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        arkui_call(node, ctx) || self.inner.extract_call(node, ctx)
    }
    fn pre_parse<'a>(&self, source: &'a str, path: &str) -> Cow<'a, str> {
        self.inner.pre_parse(source, path)
    }
    fn is_ambient_function(&self, node: Node, file_path: &str) -> bool {
        self.inner.is_ambient_function(node, file_path)
    }
    fn re_export_as_written(&self, source: &str) -> bool {
        self.inner.re_export_as_written(source)
    }
    fn begin_file(&self, root: Node, ctx: &mut ExtractorContext) {
        self.inner.begin_file(root, ctx)
    }
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        self.inner.visit_node(node, ctx)
    }
    fn extract_import(&self, node: Node, statement_source: &WalkSource<'_>, ctx: &mut ExtractorContext) -> ImportHookOutcome {
        self.inner.extract_import(node, statement_source, ctx)
    }
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        self.inner.extract_package(node, source)
    }
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        self.inner.resolve_name(node, source)
    }
    fn recover_mangled_name(&self, name: String) -> String {
        self.inner.recover_mangled_name(name)
    }
    fn resolve_body<'a>(&self, node: Node<'a>, field: &str) -> Option<Node<'a>> {
        self.inner.resolve_body(node, field)
    }
    fn declaration_wrapper<'a>(&self, node: Node<'a>) -> Option<Node<'a>> {
        self.inner.declaration_wrapper(node)
    }
    fn body_docstring(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        self.inner.body_docstring(node, source)
    }
    fn property_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        self.inner.property_name(node, source)
    }
    fn classify_class(&self, node: Node) -> NodeKind {
        self.inner.classify_class(node)
    }
    fn classify_method(&self, node: Node) -> Option<NodeKind> {
        self.inner.classify_method(node)
    }
    fn classify_method_in(&self, node: Node, source: &WalkSource<'_>) -> Option<NodeKind> {
        self.inner.classify_method_in(node, source)
    }
    fn type_alias_kind(&self, node: Node, source: &WalkSource<'_>) -> Option<NodeKind> {
        self.inner.type_alias_kind(node, source)
    }
    fn receiver_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        self.inner.receiver_type(node, source)
    }
    fn class_scope(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        self.inner.class_scope(node, source)
    }
    fn misparsed_function(&self, name: &str, node: Node, source: &WalkSource<'_>) -> bool {
        self.inner.misparsed_function(name, node, source)
    }
    fn synthesize_members(&self, node: Node, ctx: &mut ExtractorContext) {
        self.inner.synthesize_members(node, ctx)
    }
    fn bare_call(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        self.inner.bare_call(node, source)
    }
    fn member_read<'tree>(
        &self,
        node: Node<'tree>,
        parent: Option<Node<'tree>>,
        source: &WalkSource<'_>,
    ) -> Option<(String, Node<'tree>)> {
        self.inner.member_read(node, parent, source)
    }
}
