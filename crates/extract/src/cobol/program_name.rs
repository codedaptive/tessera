//! cobol.ts:424-432 `programName`: a program's PROGRAM-ID.

use super::{js_trimmed, named_children, strip_quotes};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The text of `identification_division > program_name`, trimmed, unquoted, then without one trailing period;
/// None when the program has no such child.
pub(crate) fn program_name<'s>(program: Node, source: WalkSource<'s>) -> Option<&'s str> {
    let division = named_children(program).into_iter().find(|c| c.kind() == "identification_division")?;
    let name = named_children(division).into_iter().find(|c| c.kind() == "program_name")?;
    let text = strip_quotes(js_trimmed(source.node_text(name)));
    Some(text.strip_suffix('.').unwrap_or(text))
}
