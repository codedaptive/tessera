//! AST-dependent hooks. A true `visit_node` skips default traversal but still gets a bounded function-ref scan.
//! A true `extract_call` skips only default call extraction, leaving child traversal to the caller.

use super::{ExtractorContext, ImportHookOutcome};
use ::shared::NodeKind;
use ::tree_sitter::Node;
use std::borrow::Cow;

pub trait LanguageHooks {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Borrowed(source)
    }
    fn is_ambient_function(&self, _node: Node, _file_path: &str) -> bool {
        false
    }
    fn re_export_as_written(&self, _source: &str) -> bool {
        false
    }
    fn begin_file(&self, _root: Node, _ctx: &mut ExtractorContext) {}
    fn visit_node(&self, _node: Node, _ctx: &mut ExtractorContext) -> bool {
        false
    }
    fn extract_call(&self, _node: Node, _ctx: &mut ExtractorContext) -> bool {
        false
    }
    /// `statement_source` is the text the statement is read from: the source as written for a re-export
    /// when `re_export_as_written` asks, otherwise the pre-parsed `ctx.source`. `Absent` means the language has no
    /// import hook, which alone permits the generic statement fallback (tree-sitter.ts:4768-4839).
    fn extract_import(
        &self,
        _node: Node,
        _statement_source: &str,
        _ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ImportHookOutcome::Absent
    }
    fn extract_package(&self, _node: Node, _source: &str) -> Option<String> {
        None
    }
    fn resolve_name(&self, _node: Node, _source: &str) -> Option<String> {
        None
    }
    fn recover_mangled_name(&self, name: String) -> String {
        name
    }
    fn resolve_body<'a>(&self, _node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        None
    }
    fn declaration_wrapper<'a>(&self, _node: Node<'a>) -> Option<Node<'a>> {
        None
    }
    fn body_docstring(&self, _node: Node, _source: &str) -> Option<String> {
        None
    }
    fn property_name(&self, _node: Node, _source: &str) -> Option<String> {
        None
    }
    fn classify_class(&self, _node: Node) -> NodeKind {
        NodeKind::Class
    }
    fn classify_method(&self, _node: Node) -> Option<NodeKind> {
        Some(NodeKind::Method)
    }
    fn classify_method_in(&self, node: Node, _source: &str) -> Option<NodeKind> {
        self.classify_method(node)
    }
    fn type_alias_kind(&self, _node: Node, _source: &str) -> Option<NodeKind> {
        None
    }
    fn receiver_type(&self, _node: Node, _source: &str) -> Option<String> {
        None
    }
    fn class_scope(&self, _node: Node, _source: &str) -> Option<String> {
        None
    }
    fn misparsed_function(&self, _name: &str, _node: Node) -> bool {
        false
    }
    /// The walker's form: a hook that must read the node's text overrides this one.
    fn misparsed_function_in(&self, name: &str, node: Node, _source: &str) -> bool {
        self.misparsed_function(name, node)
    }
    fn synthesize_members(&self, _node: Node, _ctx: &mut ExtractorContext) {}
    fn bare_call(&self, _node: Node, _source: &str) -> Option<String> {
        None
    }
    /// `parent` is the body visitor's traversal parent: `None` for the body root it was handed, so a read is
    /// never judged against a parent the walk did not come from (tree-sitter.ts:7464-7466).
    fn member_read<'tree>(
        &self,
        _node: Node<'tree>,
        _parent: Option<Node<'tree>>,
    ) -> Option<(String, Node<'tree>)> {
        None
    }
    /// The walker's form: a hook that must read the node's text overrides this one.
    fn member_read_in<'tree>(
        &self,
        node: Node<'tree>,
        parent: Option<Node<'tree>>,
        _source: &str,
    ) -> Option<(String, Node<'tree>)> {
        self.member_read(node, parent)
    }
}

impl LanguageHooks for () {}
