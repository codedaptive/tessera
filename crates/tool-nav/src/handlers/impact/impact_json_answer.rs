//! `impact_json_answer`: a `codegraph_impact` call's JSON answer, read in one state of the index.
//! No sibling test: it reads a real store. `crates/tessera/tests/tools/tool_impact_json.rs` proves it.

use serde_json::{json, Map, Value};

use ::graph::graph::symbol_lookup::group_definitions;
use ::graph::graph::traversal::{GraphTraverser, Subgraph};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;
use ::store::{StateRead, StoreError};
use ::tool_support::completeness::{
    completeness_json, index_state_json, not_found_completeness, stale_files, unsettled_completeness, used_records,
    Completeness,
};
use ::tool_support::folder::is_outside_folder;
use ::tool_support::handlers::symbols::{file_miss_note_text, find_all_symbols};
use ::tool_support::handlers::{clamped_number, tool_failure};
use ::tool_support::project::IndexedProject;

use super::{impact_completeness, impact_json};

/// The answer for `symbol` as pretty-printed JSON, never cut short (SPEC-codegraph-server rules 45, 49 and 53):
/// `impact_json` over the full radius of every definition (session focus is not applied, as in the CLI), then
/// `completeness` (`impact_completeness`, with `incomplete-index` and `stale` added for the state read and the used
/// files that differ on disk), `indexState`, and `staleFiles` when any used file is stale. `depth` and `file` are read
/// as the text answer reads them. A `file` that matched no definition gives the CLI's `note`; a symbol not found has no
/// definitions, the `note` `Symbol "X" not found in the codebase` with its did-you-mean note, and the completeness
/// `not_found_completeness` judges, as the text answer has. A read whose every try saw the index change is only
/// `completeness` (`unsettled_completeness`) and `indexState`; a failed store read is the call's failure
/// (`tool_failure`).
pub(crate) fn impact_json_answer(project: &IndexedProject, args: &Map<String, Value>, symbol: &str) -> ToolResult {
    let value = match project.read_state(|p| read_impact(p, args, symbol)) {
        Err(err) => return tool_failure(&err.to_string()),
        Ok(StateRead::Unsettled { states }) => json!({
            "completeness": completeness_json(&unsettled_completeness()),
            "indexState": index_state_json(&states),
        }),
        Ok(StateRead::Read { value: (mut answer, mut completeness, used), states }) => {
            let stale = stale_files(ProjectHandle::root(project), &used);
            completeness.add_state(&states, &stale);
            answer.insert("completeness".into(), completeness_json(&completeness));
            answer.insert("indexState".into(), index_state_json(&states));
            if !stale.is_empty() {
                answer.insert("staleFiles".into(), json!(stale));
            }
            Value::Object(answer)
        }
    };
    // Serializing a `Value` cannot fail: every key is a string.
    ToolResult::text(serde_json::to_string_pretty(&value).unwrap_or_default())
}

/// One try of the read: the answer's object, its completeness before the state is added, and the records of every
/// radius node's file. A store error met by the lookup ends the try; one met later is the try's outcome through
/// `read_state`, which takes the graph's error after every try.
fn read_impact(
    project: &IndexedProject,
    args: &Map<String, Value>,
    symbol: &str,
) -> Result<(Map<String, Value>, Completeness, Vec<FileRecord>), StoreError> {
    let depth = clamped_number(args, "depth", 2.0, 1.0, 10.0).ceil() as u32;
    let file = args.get("file").and_then(Value::as_str);
    let matches = find_all_symbols(project, symbol);
    if let Some(err) = project.graph().take_error() {
        return Err(err);
    }
    if matches.nodes.is_empty() {
        let note = format!("Symbol \"{symbol}\" not found in the codebase{}", matches.note);
        let answer = impact_json(symbol, depth, file, false, Some(&note), &[], &[]);
        return Ok((answer, not_found_completeness(project, symbol)?, Vec::new()));
    }
    let grouped = group_definitions(&matches.nodes, file);
    // Asked only on a miss, because `is_outside_folder` may run git.
    let note = file
        .filter(|_| grouped.filtered_out)
        .map(|f| file_miss_note_text(symbol, f, is_outside_folder(ProjectHandle::root(project), f)));
    let traverser = GraphTraverser::new(project.graph());
    let radii: Vec<Subgraph> =
        grouped.groups.iter().flatten().map(|node| traverser.get_impact_radius(&node.id, depth)).collect();
    let completeness = impact_completeness(project, &traverser, &radii, depth);
    let used = used_records(project, radii.iter().flat_map(Subgraph::nodes).map(|node| node.file_path.as_str()));
    let answer = impact_json(symbol, depth, file, grouped.filtered_out, note.as_deref(), &grouped.groups, &radii);
    Ok((answer, completeness, used))
}
