//! `explore_parts`: explore's answer read in one state of the index, with the emission of the read that settled.
use super::build_explore_with_capabilities::build_explore_with_capabilities;
use crate::explore::session::ExploreEmission;
use crate::explore::session::ExploreProjectState;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::store::StateRead;
use ::tool_support::completeness::{stale_files, used_records};
use ::tool_support::handlers::{one_state_text, tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Builds explore's answer to `query` in one state of `project`'s index (`IndexedProject::read_state`;
/// SPEC-codegraph-server rule 54). The build may run up to `STATE_READ_TRIES` times, so it changes nothing outside the
/// call, except that `CODEGRAPH_EXPLORE_DEBUG` diagnostics are written once per try. A settled answer ends, after a
/// blank line, with a `Stale: <path>` line for each file it has a section for that differs on disk from the index
/// (`stale_files`, rule 53), then the `Index:` lines of the state it was read from; the emission it returns is that
/// try's, with `response_bytes` counting the whole text returned. The used files are those of the answer's file
/// sections (`section_paths`), their records read in the same state (`used_records`). The explore text goes to
/// `one_state_text` as the `tail` it keeps whole, never as the `body` it cuts at the generic output cap: explore
/// bounds its own text (`finish_explore`'s ceiling), and a cut would drop source the emission records as delivered. A failed build or
/// store error is the call's failure, with no `Index:` line and no emission. A read that never settled answers
/// `one_state_text`'s unsettled text, with no rows and no emission.
pub(crate) fn explore_parts(
    project: &IndexedProject,
    query: &str,
    args: &Map<String, Value>,
    prior: Option<&ExploreProjectState>,
    node_listed: bool,
) -> (ToolResult, Option<ExploreEmission>) {
    let outcome = match project.read_state(|p| {
        Ok(build_explore_with_capabilities(p, query, args, prior, node_listed).map(|answer| {
            let used = used_records(p, section_paths(&answer.text));
            (answer, used)
        }))
    }) {
        Ok(outcome) => outcome,
        Err(error) => return (tool_failure(&error.to_string()), None),
    };
    match outcome {
        StateRead::Read { value: Ok((answer, used)), states } => {
            let stale = stale_files(project.root(), &used);
            let mut emission = answer.emission;
            let result = one_state_text(
                StateRead::Read {
                    value: OneStateAnswer::Answer {
                        body: String::new(),
                        tail: answer.text,
                        completeness: None,
                        used,
                    },
                    states,
                },
                &stale,
            );
            emission.response_bytes = result.content[0].text.encode_utf16().count() as u64;
            (result, Some(emission))
        }
        StateRead::Read { value: Err(message), .. } => (tool_failure(&message), None),
        StateRead::Unsettled { states } => (one_state_text(StateRead::Unsettled { states }, &[]), None),
    }
}

/// The paths of the file sections in `text`, first first: each section opens with its header line,
/// `**`<path>`**` (`file_section_header`), outside any source fence; a stale file's header-only section counts.
fn section_paths(text: &str) -> Vec<&str> {
    let mut fenced = false;
    let mut paths = Vec::new();
    for line in text.split('\n') {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            if let Some((path, _)) = line.strip_prefix("**`").and_then(|rest| rest.split_once("`**")) {
                paths.push(path);
            }
        }
    }
    paths
}
