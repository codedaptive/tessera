//! Atom spelling strips just the paired quoted-atom delimiters, not escapes inside them.

use ::tree_sitter::Node;

pub(crate) fn atom_text(node: Node, source: &str) -> String {
    let text = &source[node.byte_range()];
    text.strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .unwrap_or(text)
        .to_string()
}
