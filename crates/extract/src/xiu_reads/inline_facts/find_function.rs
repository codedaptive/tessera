//! `find_function`: the function with a body that starts at an index position.

use super::FunctionPosition;
use crate::xiu_reads::utf16_column::utf16_column;
use ::shared::Language;
use ::tree_sitter::{Node, Tree};

/// The Rust `function_item` or Python `function_definition` in `tree` whose start (1-based line, UTF-16 column)
/// is `position`, with its body; `None` when no such function starts there or it has no body.
pub(super) fn find_function<'t>(
    tree: &'t Tree,
    content: &str,
    language: Language,
    position: FunctionPosition,
) -> Option<(Node<'t>, Node<'t>)> {
    let kind = match language {
        Language::Rust => "function_item",
        _ => "function_definition",
    };
    let row = usize::try_from(position.start_line.checked_sub(1)?).ok()?;
    let starts = ::kernel::textutil::line_starts(content);
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.start_position().row > row || node.end_position().row < row {
            continue;
        }
        if node.kind() == kind
            && node.start_position().row == row
            && utf16_column(content, &starts, node.start_byte()) == position.start_column
        {
            return Some((node, node.child_by_field_name("body")?));
        }
        let mut cursor = node.walk();
        stack.extend(node.named_children(&mut cursor));
    }
    None
}
