//! The string value of a body's direct attribute (`alias = "east"`).

use super::{find_string_lit, named_child_of_kind, string_lit_value};
use ::tree_sitter::Node;

/// The first attribute called `name` decides: `None` when it holds no string literal, or when there is none.
pub(crate) fn read_string_attr(body: Node, name: &str, source: &str) -> Option<String> {
    let mut cursor = body.walk();
    let attr = body.named_children(&mut cursor).find(|c| {
        c.kind() == "attribute" && named_child_of_kind(*c, "identifier").is_some_and(|id| &source[id.byte_range()] == name)
    })?;
    let lit = find_string_lit(named_child_of_kind(attr, "expression")?)?;
    Some(string_lit_value(lit, source))
}
