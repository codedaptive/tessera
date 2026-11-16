//! Test-only VB.NET syntax for the walker's VB.NET branches: the vendored grammar, a parse helper and a minimal
//! extractor configuration. Holds an `unsafe` block: the grammar is reached through its raw C entry point
//! `kernel_grammars::tree_sitter_vbnet` (`LanguageFn::from_raw`), which Rust cannot check.

use super::{extract_tree_sitter, LanguageExtractor, LanguageHooks};
use ::shared::{ExtractionResult, Language};
use ::tree_sitter::Node;

pub fn vbnet_grammar() -> ::tree_sitter::Language {
    // SAFETY: `tree_sitter_vbnet` is the C entry point kernel-grammars compiles and links; it takes no arguments and
    // returns the static `TSLanguage` its generated parser defines.
    unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_vbnet) }.into()
}

/// Parses `source` with the VB.NET grammar and hands `f` the root.
pub fn with_vbnet_tree(source: &str, f: impl FnOnce(Node)) {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&vbnet_grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    f(tree.root_node());
}

/// The first node of `kind` in pre-order.
pub fn first_of_kind<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    if node.kind() == kind {
        return Some(node);
    }
    let mut cursor = node.walk();
    let children: Vec<Node<'t>> = node.named_children(&mut cursor).collect();
    children.into_iter().find_map(|child| first_of_kind(child, kind))
}

/// Classes, methods, properties and calls of VB.NET, with each declaration its own body as the language's.
struct VbnetFixture;

impl LanguageHooks for VbnetFixture {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        Some(node)
    }
}

impl LanguageExtractor for VbnetFixture {
    fn grammar(&self) -> ::tree_sitter::Language {
        vbnet_grammar()
    }
    fn language(&self) -> Language {
        Language::Vbnet
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_declaration"]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &["method_declaration"]
    }
    fn property_types(&self) -> &'static [&'static str] {
        &["property_declaration"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["invocation_expression"]
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        &VbnetFixture
    }
}

/// The walker's result for `source` under the fixture configuration.
pub fn extract_vbnet(source: &str) -> ExtractionResult {
    extract_tree_sitter("Fixture.vb", source, &VbnetFixture)
}
