//! Test support: runs a check on one function of a source text, for the helper tables of `inline_facts`.

use super::find_function::find_function;
use super::FunctionPosition;
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language;
use ::tree_sitter::Node;

/// `check` applied to the function and its body that start at `line` (1-based) and `column` of `content`; panics
/// when the function has no body.
pub(super) fn with_function<T>(
    content: &str,
    language: Language,
    (line, column): (u32, u32),
    check: impl FnOnce(Node, Node) -> T,
) -> T {
    let tree = xiu_tree(content, language).expect("Rust and Python parse");
    let position = FunctionPosition { start_line: line, start_column: column };
    let (function, body) = find_function(&tree, content, language, position).expect("a function starts there");
    check(function, body.expect("the function has a body"))
}
