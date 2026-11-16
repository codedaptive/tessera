//! cobol.ts:429-437 `programName`: a program's PROGRAM-ID.

use super::{js_trimmed, named_children, strip_quotes};
use ::tree_sitter::Node;

/// The text of `identification_division > program_name`, trimmed, unquoted, then without one trailing period;
/// None when the program has no such child.
pub(crate) fn program_name<'s>(program: Node, source: &'s str) -> Option<&'s str> {
    let division = named_children(program).into_iter().find(|c| c.kind() == "identification_division")?;
    let name = named_children(division).into_iter().find(|c| c.kind() == "program_name")?;
    let text = strip_quotes(js_trimmed(&source[name.byte_range()]));
    Some(text.strip_suffix('.').unwrap_or(text))
}
