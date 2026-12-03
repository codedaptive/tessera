//! `neighbour_answer`: the answer of `codegraph_callers` and `codegraph_callees`.

use super::definition_heading::definition_heading;
use super::file_filter_note::file_filter_note;
use super::find_all_symbols::find_all_symbols;
use super::format_node_list::format_node_list;
use super::neighbour_nodes;
use super::neighbour_side::NeighbourSide;
use super::NeighbourRows;
use super::node_list_line::node_list_line;
use super::outside_focus_lines;
use super::unlinked_names_note::unlinked_names_note;
use ::shared::{Edge, Node};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::graph::graph::symbol_lookup::group_definitions;
use crate::completeness::{callers_completeness, completeness_line};
use crate::folder::is_outside_folder;
use crate::handlers::focus::focus_prefixes_of_call;
use crate::handlers::focus::split_by_focus;
use crate::handlers::clamped_number;
use crate::handlers::required_string;
use crate::handlers::tool_failure;
use crate::project::IndexedProject;
use crate::text::truncate_output_leaving;
use serde_json::{Map, Value};

/// The fork's callers/callees answers (src/mcp/tools.ts, 4fdda779). Required `symbol`, optional definition
/// `file`, limit default 20 clamped to 1..=100. Slices use its integer part; notices retain the numeric value.
/// Callers show call sites then partition by focus; callees show declarations and ignore focus. Both mark
/// recursion. Lookup and traversal failures are reported on this call, with no further text. A callers answer that
/// prints no callers for a definition (the single `No callers found in the index for "X"` or a section's
/// `- (no callers found in the index)`) ends with the unlinked-callers note when failed references carry the
/// definitions' name. Every callers answer for a found symbol then ends with a blank line and the completeness line
/// (`callers_completeness` over the callers it prints, `completeness_line`; SPEC-codegraph-server rules 45-47). The
/// note and the line are kept whole: the body before them is cut shorter to leave them room, so the answer keeps the bound
/// `truncate_output_leaving` states; the single empty answer is not cut. Callees read neither and carry neither.
pub fn neighbour_answer(
    project: &IndexedProject,
    args: &Map<String, Value>,
    side: NeighbourSide,
) -> ToolResult {
    let symbol = match required_string(args, "symbol") {
        Ok(symbol) => symbol,
        Err(refused) => return refused,
    };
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
        return tool_failure(&err.to_string());
    }
    if matches.nodes.is_empty() {
        return ToolResult::text(format!(
            "Symbol \"{symbol}\" not found in the codebase{}",
            matches.note
        ));
    }
    let grouped = group_definitions(&matches.nodes, file);
    let outside = grouped.filtered_out
        && file.is_some_and(|f| is_outside_folder(ProjectHandle::root(project), f));
    let filter_note = file_filter_note(symbol, file, grouped.filtered_out, outside);
    let (word, title, none, no_rows) = match side {
        NeighbourSide::Callers => ("callers", "Callers", "No callers found in the index", "- (no callers found in the index)"),
        NeighbourSide::Callees => ("callees", "Callees", "No callees found", "- (no callees)"),
    };
    let mut cut_short = false;
    let mut shown_callers: Vec<Node> = Vec::new();
    let mut shown_edges: Vec<Edge> = Vec::new();
    let (body, tail) = if let [group] = grouped.groups.as_slice() {
        let found = neighbour_nodes(project, group, side);
        if found.nodes.is_empty() {
            let unlinked = unlinked_suffix(project, side, true, &matches.nodes);
            (String::new(), format!("{none} for \"{symbol}\"{}{filter_note}{unlinked}", matches.note))
        } else {
            let narrowed = file.is_some_and(|f| !f.is_empty()) && !grouped.filtered_out;
            let note = if narrowed { "" } else { matches.note.as_str() };
            let (inside, outside) = split_by_focus(&found.nodes, prefixes.as_deref());
            keep_shown(&found, &inside, &outside, take, &mut shown_callers, &mut shown_edges);
            cut_short = inside.len() as f64 > limit;
            let cut = if cut_short {
                format!(
                    "\n\n> Showing {limit} of {} {word}; pass `limit` (up to 100) to widen.",
                    inside.len()
                )
            } else {
                String::new()
            };
            let shown = &inside[..inside.len().min(take)];
            let list = format_node_list(
                shown, &format!("{title} of {symbol}"),
                &found.labels, &found.locations, &found.recursive,
            );
            let outside = if outside.is_empty() {
                String::new()
            } else {
                format!("\n\n{}", outside_focus_lines(&outside, &found.labels, limit))
            };
            (format!("{list}{cut}{outside}{note}{filter_note}"), String::new())
        }
    } else {
        let mut lines = vec![format!(
            "**{title} of {symbol} — {} distinct definitions (narrow with `file`)**",
            grouped.groups.len()
        )];
        let mut bare = false;
        for group in &grouped.groups {
            let found = neighbour_nodes(project, group, side);
            lines.push(String::new());
            lines.push(definition_heading(group));
            if found.nodes.is_empty() {
                lines.push(no_rows.to_string());
                bare = true;
                continue;
            }
            let (inside, outside) = split_by_focus(&found.nodes, prefixes.as_deref());
            keep_shown(&found, &inside, &outside, take, &mut shown_callers, &mut shown_edges);
            if inside.is_empty() {
                lines.push(format!("- (no {word} found inside the focus)"));
            }
            for node in inside.iter().take(take) {
                lines.push(node_list_line(
                    node,
                    found.labels.get(&node.id).map(String::as_str),
                    found.locations.get(&node.id).map(String::as_str),
                    found.recursive.contains(&node.id),
                ));
            }
            if inside.len() as f64 > limit {
                cut_short = true;
                lines.push(format!(
                    "- … +{} more (pass `limit` to widen)",
                    inside.len() as f64 - limit
                ));
            }
            if !outside.is_empty() {
                lines.push(String::new());
                lines.push(outside_focus_lines(&outside, &found.labels, limit));
            }
        }
        let tail = unlinked_suffix(project, side, bare, &matches.nodes);
        (format!("{}{filter_note}", lines.join("\n")), tail)
    };
    let end = match side {
        NeighbourSide::Callers => {
            let judged = callers_completeness(
                project, grouped.groups.iter().flatten(), &shown_callers, &shown_edges, cut_short.then_some(limit),
            );
            format!("{tail}\n\n{}", completeness_line(&judged))
        }
        NeighbourSide::Callees => tail,
    };
    if let Some(err) = project.graph().take_error() {
        return tool_failure(&err.to_string());
    }
    ToolResult::text(format!("{}{end}", truncate_output_leaving(&body, end.encode_utf16().count())))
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

/// Adds the neighbours one group prints, the first `take` inside the focus and the first `take` outside it, to
/// `shown`, and their call-site edges (`NeighbourRows::sites`, none for callees) to `edges`.
fn keep_shown(found: &NeighbourRows, inside: &[Node], outside: &[Node], take: usize, shown: &mut Vec<Node>, edges: &mut Vec<Edge>) {
    for node in inside.iter().take(take).chain(outside.iter().take(take)) {
        edges.extend(found.sites.get(&node.id).into_iter().flatten().cloned());
        shown.push(node.clone());
    }
}
