//! `statement_text`: the inlinable body text of a function's one statement (SPEC rule 64).

use super::node_text::node_text;
use ::tree_sitter::Node;

/// The text of `statement` as written, without a leading `return` and without a trailing `;`: the returned
/// expression (empty for a bare `return`), the expression of an expression statement, or the statement itself.
pub(super) fn statement_text(statement: Node, content: &str) -> String {
    let value = match statement.kind() {
        "expression_statement" if statement.named_child_count() == 1 => {
            return statement.named_child(0).map_or_else(String::new, |inner| statement_text(inner, content));
        }
        "return_expression" | "return_statement" => statement.named_child(0),
        _ => Some(statement),
    };
    value
        .map_or("", |value| node_text(value, content))
        .trim_end_matches(';')
        .trim_end()
        .to_owned()
}
