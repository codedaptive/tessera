//! `superclasses_of`: the classes a TS/JS class `extends`.

use super::extends_clause::extends_clause;
use super::is_js_super_call_language::is_js_super_call_language;
use crate::name_match::word_positions;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;
use ::shared::NodeKind;

/// The lines a class header is read over: its first line and the 30 after it, as `header_of` reads one (fork
/// `typeHeader`, `name-matcher.ts:14435-14439`).
const HEADER_LINES: usize = 31;

/// The `extends` clause of `cls`'s own declaration (`extends_clause`), read from its first line through at most the
/// 30 after it and its last; `None` when its file or its `class` keyword cannot be read.
fn own_extends_clause(cls: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    let lines = file_lines(ctx, &cls.file_path)?;
    let first = cls.start_line.saturating_sub(1) as usize;
    let end = lines.len().min(cls.end_line as usize).min(first + HEADER_LINES);
    extends_clause(&lines.get(first..end)?.join("\n"))
}

/// The classes of the super-call languages that `cls` `extends` (fork `superclassesOf` over `getSuperclassNodes`,
/// `js-super-calls.ts:125-127`, `index.ts:1160-1170`): of its resolved supertype nodes, the classes its own header's
/// `extends` clause names as a whole word, so a class it `implements` is none. When the header cannot be read, every
/// class among them, since the supertype nodes alone cannot tell `extends` from `implements`.
pub(super) fn superclasses_of(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let clause = own_extends_clause(cls, ctx);
    ctx.get_supertype_nodes(&cls.id)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && is_js_super_call_language(n.language))
        .filter(|n| clause.as_deref().is_none_or(|c| !word_positions(c, &n.name).is_empty()))
        .collect()
}
