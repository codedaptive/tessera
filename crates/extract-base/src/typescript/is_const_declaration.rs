//! isConst, fork 4fdda779 languages/typescript.ts:286-296 and javascript.ts:84-92.

use ::tree_sitter::Node;

/// A `lexical_declaration` written with `const`; `let`, and `var` (a `variable_declaration`), are not.
pub(crate) fn is_const_declaration(node: Node) -> bool {
    node.kind() == "lexical_declaration" && node.children(&mut node.walk()).any(|child| child.kind() == "const")
}
