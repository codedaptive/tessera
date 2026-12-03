//! `impact_parts`: the parts of a `codegraph_impact` answer, read in one state.

use std::collections::HashSet;

use serde_json::{Map, Value};

use ::graph::graph::symbol_lookup::group_definitions;
use ::graph::graph::traversal::{GraphTraverser, Subgraph};
use ::server_core::projects::ProjectHandle;
use ::shared::Node;
use ::tool_support::completeness::{not_found_completeness, used_records};
use ::tool_support::folder::is_outside_folder;
use ::tool_support::handlers::focus::focus_prefixes_of_call;
use ::tool_support::handlers::symbols::file_filter_note;
use ::tool_support::handlers::symbols::find_all_symbols;
use ::tool_support::handlers::symbols::line_suffix;
use ::tool_support::handlers::clamped_number;
use ::tool_support::handlers::tool_failure;
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::IndexedProject;

use super::format_focused_impact;
use super::impact_completeness;
use super::uncertain_entries;

/// The fork's `handleImpact` answer for `symbol`, as `handle_impact` runs it inside one state of the index.
/// `depth` defaults to 2, held to 1..=10 (a fraction walks as the next whole depth, as the fork's
/// `depth >= maxDepth` test does); `file` narrows to the definitions in that file. Each definition's impact radius
/// (`get_impact_radius`) merges over its same-file overloads, each node once in the order first met. One definition
/// is one report, ending with the aggregation note unless `file` narrowed it; several get a report each under the
/// fork's heading. The full-repo radius is partitioned by session focus only after traversal; a report with no
/// symbol inside the focus is headed `No impact found in the index for "X"`. An entry that the group's radii reach
/// only through uncertain edges (`uncertain_entries`) carries `[reached only through uncertain edges]`
/// (SPEC-codegraph-server rule 49). A found symbol's `body` is the reports, trimmed of trailing newlines, with
/// `impact_completeness` over every definition's radius (rules 45-47) and the records (`used_records`) of every
/// radius node's file. A symbol not found is the `tail` `Symbol "X" not found in the codebase` with its note, with
/// `not_found_completeness` and no used files. A failed read is `Failed` (`tool_failure`), with no further text.
pub(crate) fn impact_parts(project: &IndexedProject, args: &Map<String, Value>, symbol: &str) -> OneStateAnswer {
    let depth = clamped_number(args, "depth", 2.0, 1.0, 10.0).ceil() as u32;
    let file = args.get("file").and_then(Value::as_str);
    let prefixes = focus_prefixes_of_call(project, args, false);
    let matches = find_all_symbols(project, symbol);
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    if matches.nodes.is_empty() {
        let tail = format!("Symbol \"{symbol}\" not found in the codebase{}", matches.note);
        return match not_found_completeness(project, symbol) {
            Ok(judged) => OneStateAnswer::Answer { body: String::new(), tail, completeness: Some(judged), used: Vec::new() },
            Err(error) => OneStateAnswer::Failed(tool_failure(&error.to_string())),
        };
    }
    let grouped = group_definitions(&matches.nodes, file);
    let outside = grouped.filtered_out
        && file.is_some_and(|f| is_outside_folder(ProjectHandle::root(project), f));
    let filter_note = file_filter_note(symbol, file, grouped.filtered_out, outside);
    let traverser = GraphTraverser::new(project.graph());
    let mut radii = Vec::new();
    let mut report = |label: &str, group: &[Node]| {
        let first = radii.len();
        let mut seen = HashSet::new();
        let mut merged = Vec::new();
        for node in group {
            let radius = traverser.get_impact_radius(&node.id, depth);
            for hit in radius.nodes() {
                if seen.insert(hit.id.clone()) {
                    merged.push(hit.clone());
                }
            }
            radii.push(radius);
        }
        let uncertain = uncertain_entries(&radii[first..]);
        format_focused_impact(label, &merged, prefixes.as_deref(), &uncertain)
    };
    let text = if let [group] = grouped.groups.as_slice() {
        let narrowed = file.is_some_and(|f| !f.is_empty()) && !grouped.filtered_out;
        let note = if narrowed { "" } else { matches.note.as_str() };
        format!("{}{note}{filter_note}", report(symbol, group))
    } else {
        let mut sections = vec![format!(
            "**Impact of {symbol} — {} distinct definitions (each with its own blast radius; narrow with `file`)**",
            grouped.groups.len()
        )];
        for group in &grouped.groups {
            let head = &group[0];
            let label = format!("{} ({}{})", head.qualified_name, head.file_path, line_suffix(head.start_line));
            sections.push(String::new());
            sections.push(report(&label, group));
        }
        format!("{}{filter_note}", sections.join("\n"))
    };
    let completeness = impact_completeness(project, &traverser, &radii, depth);
    let used = used_records(project, radii.iter().flat_map(Subgraph::nodes).map(|node| node.file_path.as_str()));
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    OneStateAnswer::Answer {
        body: text.trim_end_matches('\n').to_string(),
        tail: String::new(),
        completeness: Some(completeness),
        used,
    }
}
