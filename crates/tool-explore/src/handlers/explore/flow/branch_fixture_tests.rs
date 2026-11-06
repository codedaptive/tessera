use super::*;
use tree_sitter::{Node, Parser, Tree};
pub(crate) fn parse(language: &str, text: &str) -> Tree {
    let mut parser = Parser::new();
    parser
        .set_language(&::kernel::langs::grammar_for(language).unwrap())
        .unwrap();
    parser.parse(text, None).unwrap()
}
pub(crate) fn find<'a>(node: Node<'a>, kind: &str) -> Node<'a> {
    fn visit<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
        if node.kind() == kind {
            return Some(node);
        }
        let mut cursor = node.walk();
        let found = node
            .named_children(&mut cursor)
            .find_map(|n| visit(n, kind));
        found
    }
    visit(node, kind).unwrap_or_else(|| panic!("{kind} absent from {}", node.to_sexp()))
}
pub(crate) fn label(language: &str, text: &str, needle: &str) -> String {
    let at = text.find(needle).unwrap();
    let before = &text[..at];
    let row = before.bytes().filter(|b| *b == b'\n').count();
    let column = before.rsplit('\n').next().unwrap().len();
    branch_guards_in_source(
        text,
        language,
        u32::try_from(row + 1).unwrap(),
        Some(u32::try_from(column).unwrap()),
    )
    .unwrap()
    .iter()
    .map(branch_guard_label)
    .collect::<Result<Vec<_>, _>>()
    .unwrap()
    .join(" && ")
}
