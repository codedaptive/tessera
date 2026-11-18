//! Parser-only fixtures for the generic reference algorithms; no production language adapter.

use super::super::{LanguageExtractor, LanguageHooks, WalkerOptions};
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

pub fn with_tree<T>(language: &str, source: &str, f: impl FnOnce(Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser
        .set_language(&::kernel::langs::grammar_for(language).unwrap())
        .unwrap();
    let tree = parser.parse(source, None).unwrap();
    assert!(
        !tree.root_node().has_error(),
        "{}",
        tree.root_node().to_sexp()
    );
    f(tree.root_node())
}
pub fn find<'t>(node: Node<'t>, kind: &str) -> Node<'t> {
    if node.kind() == kind {
        return node;
    }
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        if n.kind() == kind {
            return n;
        }
        for i in (0..n.named_child_count()).rev() {
            stack.push(n.named_child(i).unwrap());
        }
    }
    panic!("missing {kind} in {}", node.to_sexp());
}
pub fn normalized(language: Language, source: &str, kind: &str) -> Vec<String> {
    with_tree(language.as_str(), source, |root| {
        super::normalize_fn_value(
            find(root, kind),
            &super::function_ref_spec(language).unwrap(),
            &WalkSource::utf8(source),
            0,
        )
        .into_iter()
        .map(|(name, _, _)| name)
        .collect()
    })
}
pub struct Config {
    pub language: Language,
    pub functions: &'static [&'static str],
    pub methods: &'static [&'static str],
    pub classes: &'static [&'static str],
    pub calls: &'static [&'static str],
    pub hooks: Box<dyn LanguageHooks>,
    pub options: fn() -> WalkerOptions,
}
impl LanguageExtractor for Config {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for(self.language.as_str()).unwrap()
    }
    fn language(&self) -> Language {
        self.language
    }
    fn function_types(&self) -> &'static [&'static str] {
        self.functions
    }
    fn class_types(&self) -> &'static [&'static str] {
        self.classes
    }
    fn method_types(&self) -> &'static [&'static str] {
        self.methods
    }
    fn call_types(&self) -> &'static [&'static str] {
        self.calls
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self.hooks.as_ref()
    }
    fn options(&self) -> WalkerOptions {
        (self.options)()
    }
}
