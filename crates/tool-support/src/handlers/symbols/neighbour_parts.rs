//! `neighbour_parts`: the parts of a `codegraph_callers` or `codegraph_callees` answer, read in one state.

use super::file_filter_note::file_filter_note;
use super::find_all_symbols::find_all_symbols;
use super::format_node_list::format_node_list;
use super::neighbour_nodes;
use super::neighbour_sections::{keep_shown, neighbour_sections};
use super::neighbour_side::NeighbourSide;
use super::outside_focus_lines;
use super::unlinked_names_note::unlinked_names_note;
use ::shared::{Edge, Node};
use ::server_core::projects::ProjectHandle;
use ::graph::graph::symbol_lookup::group_definitions;
use crate::completeness::{callers_completeness, not_found_completeness, used_records};
use crate::folder::is_outside_folder;
use crate::handlers::focus::focus_prefixes_of_call;
use crate::handlers::focus::split_by_focus;
use crate::handlers::clamped_number;
use crate::handlers::tool_failure;
use crate::handlers::OneStateAnswer;
use crate::project::IndexedProject;
use serde_json::{Map, Value};

/// The fork's callers/callees answer for `symbol` (src/mcp/tools.ts, 4fdda779), as `neighbour_answer` runs it inside
/// one state of the index. Optional definition `file`, limit default 20 clamped to 1..=100. Slices use its integer
/// part; notices retain the numeric value. Callers show call sites then partition by focus; callees show declarations
/// and ignore focus. Both mark recursion. Several definitions get a section each (`neighbour_sections`). A lookup or
/// traversal failure is `Failed` (`tool_failure`), with no further text. The answer's `body` is the listing, which
/// may be cut; its `tail` is kept whole: the single empty answer (`No callers found in the index for "X"`) or
/// `Symbol "X" not found in the codebase` with their notes, and, on a callers answer that prints no callers for a
/// definition (that single answer or a section's `- (no callers found in the index)`), the unlinked-callers note when
/// failed references carry the definitions' name. Completeness (SPEC-codegraph-server rules 45-47): a callers answer
/// for a found symbol carries `callers_completeness` over the callers it prints, a callers answer for a symbol not
/// found carries `not_found_completeness`, and callees carry none. Used files (rule 53): a found symbol's answer
/// carries the records (`used_records`) of the definitions' files then the shown neighbours' files; a symbol not
/// found uses no files.
pub(crate) fn neighbour_parts(
    project: &IndexedProject,
    args: &Map<String, Value>,
    side: NeighbourSide,
    symbol: &str,
) -> OneStateAnswer {
    let limit = clamped_number(args, "limit", 20.0, 1.0, 100.0);
    let take = limit.floor() as usize;
    let file = args.get("file").and_then(Value::as_str);
    let prefixes = if side == NeighbourSide::Callers {
        focus_prefixes_of_call(project, args, false)
    } else {
        None
    };
    let matches = find_all_symbols(project, symbol);
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    if matches.nodes.is_empty() {
        let tail = format!("Symbol \"{symbol}\" not found in the codebase{}", matches.note);
        let completeness = match side {
            NeighbourSide::Callers => match not_found_completeness(project, symbol) {
                Ok(judged) => Some(judged),
                Err(error) => return OneStateAnswer::Failed(tool_failure(&error.to_string())),
            },
            NeighbourSide::Callees => None,
        };
        return OneStateAnswer::Answer { body: String::new(), tail, completeness, used: Vec::new() };
    }
    let grouped = group_definitions(&matches.nodes, file);
    let outside = grouped.filtered_out
        && file.is_some_and(|f| is_outside_folder(ProjectHandle::root(project), f));
    let filter_note = file_filter_note(symbol, file, grouped.filtered_out, outside);
    let (word, title, none) = match side {
        NeighbourSide::Callers => ("callers", "Callers", "No callers found in the index"),
        NeighbourSide::Callees => ("callees", "Callees", "No callees found"),
    };
    let mut shown: (Vec<Node>, Vec<Edge>) = (Vec::new(), Vec::new());
    let (body, tail, cut_short) = if let [group] = grouped.groups.as_slice() {
        let found = neighbour_nodes(project, group, side);
        if found.nodes.is_empty() {
            let unlinked = unlinked_suffix(project, side, true, &matches.nodes);
            (String::new(), format!("{none} for \"{symbol}\"{}{filter_note}{unlinked}", matches.note), false)
        } else {
            let narrowed = file.is_some_and(|f| !f.is_empty()) && !grouped.filtered_out;
            let note = if narrowed { "" } else { matches.note.as_str() };
            let (inside, outside) = split_by_focus(&found.nodes, prefixes.as_deref());
            keep_shown(&found, &inside, &outside, take, &mut shown);
            let cut_short = inside.len() as f64 > limit;
            let cut = if cut_short {
                format!(
                    "\n\n> Showing {limit} of {} {word}; pass `limit` (up to 100) to widen.",
                    inside.len()
                )
            } else {
                String::new()
            };
            let list = format_node_list(
                &inside[..inside.len().min(take)], &format!("{title} of {symbol}"),
                &found.labels, &found.locations, &found.recursive,
            );
            let outside = if outside.is_empty() {
                String::new()
            } else {
                format!("\n\n{}", outside_focus_lines(&outside, &found.labels, limit))
            };
            (format!("{list}{cut}{outside}{note}{filter_note}"), String::new(), cut_short)
        }
    } else {
        let (sections, bare, cut_short) =
            neighbour_sections(project, side, symbol, &grouped.groups, prefixes.as_deref(), limit, &mut shown);
        (format!("{sections}{filter_note}"), unlinked_suffix(project, side, bare, &matches.nodes), cut_short)
    };
    let definitions: Vec<&Node> = grouped.groups.iter().flatten().collect();
    let completeness = (side == NeighbourSide::Callers).then(|| {
        callers_completeness(project, definitions.iter().copied(), &shown.0, &shown.1, cut_short.then_some(limit))
    });
    let used = used_records(project, definitions.iter().copied().chain(&shown.0).map(|node| node.file_path.as_str()));
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    OneStateAnswer::Answer { body, tail, completeness, used }
}

/// The unlinked-callers note for the distinct names of `nodes` (`unlinked_names_note`), after a blank line, when the
/// answer printed no callers for a definition (`bare`); empty for callees, when not `bare`, or when no failed
/// reference carries those names. A failed read goes to the graph's error slot, which the answer reports as its
/// failure.
fn unlinked_suffix(project: &IndexedProject, side: NeighbourSide, bare: bool, nodes: &[Node]) -> String {
    if side == NeighbourSide::Callees || !bare {
        return String::new();
    }
    let note = unlinked_names_note(project, nodes).unwrap_or_else(|error| {
        project.graph().record_error(error);
        String::new()
    });
    if note.is_empty() {
        note
    } else {
        format!("\n\n{note}")
    }
}
