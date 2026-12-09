//! `read_explore`: one read of explore's answer in one state of the index, for `explore_parts`.
//! No sibling test: it reads a real store; explore_parts_tests.rs proves it through explore_parts.

use super::build_explore_with_capabilities::build_explore_with_capabilities;
use super::explore_parts::ExploreRead;
use crate::explore::session::ExploreProjectState;
use ::server_core::projects::ProjectHandle;
use ::store::{StateRead, StoreError};
use ::tool_support::completeness::{stale_files, used_records};
use ::tool_support::handlers::folder_move;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// One read of explore's answer in one state of `project`'s index, with whether the index's copied-in mark is set
/// (`Store::copied_in`), its stale used files and the folder's revision move (`folder_move`), none while the mark is
/// set or when the build failed.
pub(super) fn read_explore(
    project: &IndexedProject,
    query: &str,
    args: &Map<String, Value>,
    prior: Option<&ExploreProjectState>,
    node_listed: bool,
) -> Result<ExploreRead, StoreError> {
    let outcome = project.read_state(|p| {
        let copied_in = p.graph().store().copied_in()?;
        Ok(build_explore_with_capabilities(p, query, args, prior, node_listed).map(|answer| {
            let used = used_records(p, answer.section_paths.iter().map(String::as_str));
            (answer, used, copied_in)
        }))
    })?;
    let (stale, moved) = match &outcome {
        StateRead::Read { value: Ok((_, used, copied_in)), states } => {
            (stale_files(project.root(), used), folder_move(project, states, Some(*copied_in)))
        }
        StateRead::Read { value: Err(_), .. } => (Vec::new(), None),
        StateRead::Unsettled { states } => (Vec::new(), folder_move(project, states, None)),
    };
    Ok((outcome, stale, moved))
}
