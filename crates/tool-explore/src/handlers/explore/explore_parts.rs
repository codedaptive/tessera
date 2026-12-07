//! `explore_parts`: explore's answer read in one state of the index, caught up once first when the read showed a
//! stale file, with the emission of the read it answers from.
use super::build_explore_with_capabilities::build_explore_with_capabilities;
use super::rendering::ExploreAnswer;
use crate::explore::session::ExploreEmission;
use crate::explore::session::ExploreProjectState;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::shared::FileRecord;
use ::store::{StateRead, StoreError};
use ::tool_support::completeness::{stale_files, used_records};
use ::tool_support::handlers::xiu::catch_up;
use ::tool_support::handlers::{one_state_text, tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// One read of explore's answer in one state of the index, with the records of its used files and, when it settled
/// with an answer, the used files that differ on disk.
type ExploreRead = (StateRead<Result<(ExploreAnswer, Vec<FileRecord>), String>>, Vec<String>);

/// Builds explore's answer to `query` in one state of `project`'s index (`IndexedProject::read_state`;
/// SPEC-codegraph-server rule 54). The used files are those of the answer's file sections
/// (`ExploreAnswer::section_paths`), their records read in the same state (`used_records`). When that read settled
/// with a used file that differs on disk (`stale_files`, rule 53) and `fresh_sync` is lent, the root is caught up once
/// (`catch_up`, rule 55) and the same read runs once more; the answer is then that second read's in full, its stale
/// files, emission and diagnostics, so a file the catch-up did not bring level is still left out and listed stale.
/// Otherwise the first read is answered, with no sync. The build may run up to `STATE_READ_TRIES` times in each read,
/// so it changes nothing outside the call; its `CODEGRAPH_EXPLORE_DEBUG` diagnostics are written once, for the read
/// answered. A settled answer ends, after a blank line, with a `Stale: <path>` line for each stale used file, then the
/// `Index:` lines of the state it was read from; the emission it returns has `response_bytes` counting the whole text
/// returned. The explore text goes to `one_state_text` as the `tail` it keeps whole, never as the `body` it cuts at the
/// generic output cap: explore bounds its own text (`finish_explore`'s ceiling), and a cut would drop source the
/// emission records as delivered. A failed build or store error is the call's failure, with no `Index:` line and no
/// emission. A read that never settled answers `one_state_text`'s unsettled text, with no rows and no emission.
pub(crate) fn explore_parts(
    project: &IndexedProject,
    query: &str,
    args: &Map<String, Value>,
    prior: Option<&ExploreProjectState>,
    node_listed: bool,
    fresh_sync: Option<&dyn FreshSync>,
) -> (ToolResult, Option<ExploreEmission>) {
    let read = || read_explore(project, query, args, prior, node_listed);
    let first = match read() {
        Ok(first) => first,
        Err(error) => return (tool_failure(&error.to_string()), None),
    };
    let Some(fresh_sync) = fresh_sync.filter(|_| !first.1.is_empty()) else {
        return answer(first);
    };
    catch_up(project, fresh_sync);
    match read() {
        Ok(second) => answer(second),
        Err(error) => (tool_failure(&error.to_string()), None),
    }
}

/// One read of explore's answer in one state of `project`'s index, and its stale used files.
fn read_explore(
    project: &IndexedProject,
    query: &str,
    args: &Map<String, Value>,
    prior: Option<&ExploreProjectState>,
    node_listed: bool,
) -> Result<ExploreRead, StoreError> {
    let outcome = project.read_state(|p| {
        Ok(build_explore_with_capabilities(p, query, args, prior, node_listed).map(|answer| {
            let used = used_records(p, answer.section_paths.iter().map(String::as_str));
            (answer, used)
        }))
    })?;
    let stale = match &outcome {
        StateRead::Read { value: Ok((_, used)), .. } => stale_files(project.root(), used),
        _ => Vec::new(),
    };
    Ok((outcome, stale))
}

/// The tool answer of the read `explore_parts` answers from, writing its pending diagnostics.
fn answer((outcome, stale): ExploreRead) -> (ToolResult, Option<ExploreEmission>) {
    match outcome {
        StateRead::Read { value: Ok((answer, used)), states } => {
            if let Some((diagnostics, report)) = &answer.diagnostics {
                diagnostics.emit(report);
            }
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
