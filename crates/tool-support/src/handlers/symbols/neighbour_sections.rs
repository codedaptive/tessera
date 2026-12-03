//! `neighbour_sections`: the listing of a `codegraph_callers` or `codegraph_callees` answer for a symbol with several
//! definitions, one section each, and `keep_shown`, which `neighbour_parts` shares to collect what an answer prints.
//! No sibling test: it reads a real store. `neighbour_answer_tests.rs` proves it through `neighbour_answer`.

use super::definition_heading::definition_heading;
use super::neighbour_nodes;
use super::neighbour_side::NeighbourSide;
use super::node_list_line::node_list_line;
use super::outside_focus_lines;
use super::NeighbourRows;
use crate::handlers::focus::split_by_focus;
use crate::project::IndexedProject;
use ::shared::{Edge, Node};

/// The sectioned listing for `symbol`'s definition `groups`: the fork's heading naming how many definitions there
/// are, then per group its `definition_heading` and its neighbours inside the focus (`prefixes`, callers only), at
/// most `limit` of them (its integer part) with a `+N more` line past it, then those outside the focus. A group with
/// no neighbours prints `- (no callers found in the index)` or `- (no callees)`. The neighbours printed go into
/// `shown` (`keep_shown`). Gives the listing, whether some group printed no neighbours (`bare`), and whether a group
/// was cut at `limit`.
pub(crate) fn neighbour_sections(
    project: &IndexedProject,
    side: NeighbourSide,
    symbol: &str,
    groups: &[Vec<Node>],
    prefixes: Option<&[String]>,
    limit: f64,
    shown: &mut (Vec<Node>, Vec<Edge>),
) -> (String, bool, bool) {
    let take = limit.floor() as usize;
    let (word, title, no_rows) = match side {
        NeighbourSide::Callers => ("callers", "Callers", "- (no callers found in the index)"),
        NeighbourSide::Callees => ("callees", "Callees", "- (no callees)"),
    };
    let mut lines = vec![format!("**{title} of {symbol} — {} distinct definitions (narrow with `file`)**", groups.len())];
    let mut bare = false;
    let mut cut_short = false;
    for group in groups {
        let found = neighbour_nodes(project, group, side);
        lines.push(String::new());
        lines.push(definition_heading(group));
        if found.nodes.is_empty() {
            lines.push(no_rows.to_string());
            bare = true;
            continue;
        }
        let (inside, outside) = split_by_focus(&found.nodes, prefixes);
        keep_shown(&found, &inside, &outside, take, shown);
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
            lines.push(format!("- … +{} more (pass `limit` to widen)", inside.len() as f64 - limit));
        }
        if !outside.is_empty() {
            lines.push(String::new());
            lines.push(outside_focus_lines(&outside, &found.labels, limit));
        }
    }
    (lines.join("\n"), bare, cut_short)
}

/// Adds the neighbours one group prints, the first `take` inside the focus and the first `take` outside it, to
/// `shown.0`, and their call-site edges (`NeighbourRows::sites`, none for callees) to `shown.1`.
pub(crate) fn keep_shown(
    found: &NeighbourRows,
    inside: &[Node],
    outside: &[Node],
    take: usize,
    shown: &mut (Vec<Node>, Vec<Edge>),
) {
    for node in inside.iter().take(take).chain(outside.iter().take(take)) {
        shown.1.extend(found.sites.get(&node.id).into_iter().flatten().cloned());
        shown.0.push(node.clone());
    }
}
