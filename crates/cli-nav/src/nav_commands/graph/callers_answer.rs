//! The `callers` command, read in one state of the index (SPEC-codegraph-server rule 54).

use super::super::support::{js_slice_end, NavArgs};
use super::{
    graph_json, guidance_answer, not_found_line, print_graph_json, print_graph_text,
    read_graph_answer, state_member_lines, state_members, suggested_names, unlinked_callers_text,
    unsettled_answer, write_answer_end, GraphAnswer,
};
use ::cli_support::Glyphs;
use ::server_core::projects::ProjectHandle;
use ::shared::{FileRecord, Node};
use ::store::StateRead;
use ::tool_support::completeness::{
    callers_completeness, not_found_completeness, stale_files, used_records, Completeness,
};
use ::tool_support::project::IndexedProject;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

/// Reads the callers answer (`read_graph_answer`), its completeness and the records of the files it
/// uses in one state of the index, then adds the state's reasons and the used files that differ on
/// disk (rules 45, 53 and 54). For a symbol not found, the same read also takes the search's names
/// (`suggested_names`). Text: the fork's callers text and the unlinked-callers note, or
/// `not_found_line` over those names for a symbol not found, then one blank line and the end lines
/// (`state_member_lines`). `--json`: `graph_json`'s object with `completeness`, `indexState` and,
/// when any, `staleFiles` appended (`state_members`); for a symbol not found, one object of
/// `message` (the not-found line without its newline, in plain colours) and those members
/// (`guidance_answer`). A read that never settled answers only the `cut-short` completeness and the
/// last states (`unsettled_answer`). A store error or a failed search is the command's failure.
pub(super) fn callers_answer(
    project: &IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let symbol = options.positionals[0].as_str();
    let json = options.options.contains_key("--json");
    let read = project.read_state(|p| {
        let Some((answer, targets)) = read_graph_answer(p, root, "callers", options)? else {
            let completeness = not_found_completeness(p, symbol)?;
            return Ok((Err(suggested_names(p, symbol)), completeness, Vec::new()));
        };
        let (completeness, used) = judge(p, &answer);
        Ok((Ok((answer, targets)), completeness, used))
    });
    let (found, mut completeness, used, states) = match read.map_err(|error| error.to_string())? {
        StateRead::Read { value: (found, completeness, used), states } => {
            (found, completeness, used, states)
        }
        StateRead::Unsettled { states } => return unsettled_answer(&states, json, out),
    };
    let stale = stale_files(ProjectHandle::root(project), &used);
    completeness.add_state(&states, &stale);
    let members = state_members(Some(&completeness), &states, &stale);
    let (answer, targets) = match found {
        Ok(found) => found,
        Err(names) => {
            let names = names?;
            let line = |glyphs: &Glyphs| Ok(not_found_line(symbol, &names, glyphs));
            return guidance_answer(line, glyphs, members, json, out);
        }
    };
    if json {
        let mut value = graph_json(&answer);
        if let Value::Object(object) = &mut value {
            object.extend(members);
        }
        print_graph_json(&value, out).map_err(|error| error.to_string())?;
        return Ok(0);
    }
    let end = state_member_lines(&Value::Object(members));
    // Read before printing, so a failed read fails the command with nothing half printed.
    let unlinked = unlinked_callers_text(project, "callers", &targets, &answer.collected)?;
    let mut body = Vec::new();
    print_graph_text(&answer, glyphs, &mut body).map_err(|error| error.to_string())?;
    if !unlinked.is_empty() {
        body.extend(format!("\n{unlinked}\n").into_bytes());
    }
    write_answer_end(&String::from_utf8_lossy(&body), &end, out).map_err(|error| error.to_string())?;
    Ok(0)
}

/// The answer's completeness (`callers_completeness`) over every definition of every group, the callers each
/// definition shows within the limit, and all their edges, cut at the limit when some definition's total passes it
/// (JavaScript's `total > limit`, as the text compares them); and the records of the definitions' files, then the
/// shown callers' files.
fn judge(project: &IndexedProject, answer: &GraphAnswer<'_>) -> (Completeness, Vec<FileRecord>) {
    let definitions: Vec<&Node> = answer.collected.iter().flat_map(|entry| &entry.group).collect();
    let shown: Vec<&Node> = answer
        .collected
        .iter()
        .flat_map(|entry| &entry.nodes[..js_slice_end(entry.nodes.len(), answer.number)])
        .collect();
    let edges = answer.collected.iter().flat_map(|entry| &entry.edges);
    let cut = answer.collected.iter().any(|entry| {
        entry.nodes.len().to_string().parse::<f64>().unwrap_or(f64::INFINITY) > answer.number
    });
    let completeness =
        callers_completeness(project, definitions.iter().copied(), shown.iter().copied(), edges, cut.then_some(answer.number));
    let used = used_records(project, definitions.iter().chain(&shown).map(|node| node.file_path.as_str()));
    (completeness, used)
}
