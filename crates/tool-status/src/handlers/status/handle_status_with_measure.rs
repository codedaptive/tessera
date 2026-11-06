//! `handle_status_with_measure`: answer status with a supplied changes measurement.

use std::path::Path;

use serde_json::{Map, Value};

use ::server_core::protocol::ToolResult;
use ::store::Store;
use ::store::StoreError;
use ::repo_state::ChangesSinceIndexOptions;
use ::repo_state::PendingChangeCounts;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::project::IndexedProject;

use super::handle_status_result::handle_status_result;
use super::read_status_facts_with_measure::read_status_facts_with_measure;

/// Use the same facts and result projection as runtime status with a supplied measurement, so unit tests can
/// avoid the shared measurement worker. Arguments are unread, as in `handle_status`.
pub(crate) fn handle_status_with_measure(
    project: &IndexedProject,
    _args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
    measure: impl FnOnce(
        &Path,
        &Store,
        &ChangesSinceIndexOptions<'_>,
    ) -> Result<Option<PendingChangeCounts>, StoreError>,
) -> ToolResult {
    handle_status_result(read_status_facts_with_measure(project, measure), mismatch)
}
