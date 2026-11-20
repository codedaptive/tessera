//! `neighbour_answer`: the answer of `codegraph_callers` and `codegraph_callees`.

use super::definition_heading::definition_heading;
use super::file_filter_note::file_filter_note;
use super::find_all_symbols::find_all_symbols;
use super::format_node_list::format_node_list;
use super::neighbour_nodes;
use super::neighbour_side::NeighbourSide;
use super::node_list_line::node_list_line;
use super::outside_focus_lines;
use super::unlinked_callers_note::unlinked_callers_note;
use super::unlinked_reference_sites;
use ::shared::Node;
use ::server_core::protocol::ToolResult;
use ::graph::graph::symbol_lookup::group_definitions;
use crate::handlers::focus::focus_prefixes_of_call;
use crate::handlers::focus::split_by_focus;
use crate::handlers::clamped_number;
use crate::handlers::required_string;
use crate::handlers::tool_failure;
use crate::project::IndexedProject;
use crate::text::truncate_output;
use crate::text::truncate_output_leaving;
use serde_json::{Map, Value};

/// The fork's callers/callees answers (src/mcp/tools.ts, 4fdda779). Required `symbol`, optional definition
/// `file`, limit default 20 clamped to 1..=100. Slices use its integer part; notices retain the numeric value.
/// Callers show call sites then partition by focus; callees show declarations and ignore focus. Both mark
/// recursion. Lookup and traversal failures are reported on this call. A callers answer that prints no callers for
/// a definition (the single "No callers found" or a section's `- (no callers)`) ends with the unlinked-callers note
/// when failed references carry the definitions' name. The note is kept whole: in the sectioned answer the body is cut
/// shorter to leave it room, so that answer keeps the bound `truncate_output_leaving` states; the single "No callers
/// found" answer is not cut. Callees never read them.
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
    let filter_note = file_filter_note(symbol, file, grouped.filtered_out);
    let (word, title) = match side {
        NeighbourSide::Callers => ("callers", "Callers"),
        NeighbourSide::Callees => ("callees", "Callees"),
    };
    let text = if let [group] = grouped.groups.as_slice() {
        let found = neighbour_nodes(project, group, side);
        if found.nodes.is_empty() {
            format!(
                "No {word} found for \"{symbol}\"{}{filter_note}{}",
                matches.note,
                unlinked_suffix(project, side, true, &matches.nodes)
            )
        } else {
            let narrowed = file.is_some_and(|f| !f.is_empty()) && !grouped.filtered_out;
            let note = if narrowed { "" } else { matches.note.as_str() };
            let (inside, outside) = split_by_focus(&found.nodes, prefixes.as_deref());
            let cut = if inside.len() as f64 > limit {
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
            truncate_output(&format!("{list}{cut}{outside}{note}{filter_note}"))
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
                lines.push(format!("- (no {word})"));
                bare = true;
                continue;
            }
            let (inside, outside) = split_by_focus(&found.nodes, prefixes.as_deref());
            if inside.is_empty() {
                lines.push(format!("- (no {word} inside the focus)"));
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
        let body = format!("{}{filter_note}", lines.join("\n"));
        format!("{}{tail}", truncate_output_leaving(&body, tail.encode_utf16().count()))
    };
    if let Some(err) = project.graph().take_error() {
        return tool_failure(&err.to_string());
    }
    ToolResult::text(text)
}

/// The unlinked-callers note for the distinct names of `nodes`, after a blank line, when the answer printed no
/// callers for a definition (`bare`); empty for callees, when not `bare`, or when no failed reference carries those
/// names. A failed read goes to the graph's error slot, which the answer reports as its failure.
fn unlinked_suffix(project: &IndexedProject, side: NeighbourSide, bare: bool, nodes: &[Node]) -> String {
    if side == NeighbourSide::Callees || !bare {
        return String::new();
    }
    let mut names: Vec<&str> = Vec::new();
    for node in nodes {
        if !names.contains(&node.name.as_str()) {
            names.push(&node.name);
        }
    }
    let sites = unlinked_reference_sites(project, &names).unwrap_or_else(|error| {
        project.graph().record_error(error);
        Vec::new()
    });
    let note = unlinked_callers_note(&names.join(", "), &sites);
    if note.is_empty() {
        note
    } else {
        format!("\n\n{note}")
    }
}
