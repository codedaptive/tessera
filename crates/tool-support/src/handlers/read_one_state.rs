//! `read_one_state`: a tool's read in one state of the index, with the used files that differ on disk.
//! No sibling test: it reads a real store. The integration tests of crates/tessera/tests/tools/tool_index_state_all.rs
//! prove it.

use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::store::StateRead;

use super::one_state_answer::OneStateAnswer;
use super::tool_failure::tool_failure;
use crate::completeness::stale_files;
use crate::project::IndexedProject;

/// Runs `read` in one state of `project`'s index (`IndexedProject::read_state`; SPEC-codegraph-server rule 54) and
/// gives its outcome with the used files of a finished answer that differ on disk (`stale_files`), tested after the
/// read; any other outcome has none. A store error the read met on its settled try is a `tool_failure`.
pub(crate) fn read_one_state(
    project: &IndexedProject,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<(StateRead<OneStateAnswer>, Vec<String>), ToolResult> {
    let outcome = project.read_state(|p| Ok(read(p))).map_err(|error| tool_failure(&error.to_string()))?;
    let stale = match &outcome {
        StateRead::Read { value: OneStateAnswer::Answer { used, .. }, .. } => stale_files(project.root(), used),
        _ => Vec::new(),
    };
    Ok((outcome, stale))
}
