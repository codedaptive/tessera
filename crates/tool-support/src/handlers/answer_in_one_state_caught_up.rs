//! `answer_in_one_state_caught_up`: a tool's text answer read in one state of the index, caught up once first when
//! the read used a stale file.

use ::server_core::protocol::{FreshSync, ToolResult};

use super::one_state_answer::OneStateAnswer;
use super::one_state_text::one_state_text;
use super::read_caught_up::read_caught_up;
use crate::project::IndexedProject;

/// `read`'s answer as `read_caught_up` reads it (one state of the index, caught up once when it used a stale file
/// and `fresh_sync` is lent; SPEC-codegraph-server rules 54 and 55), as `one_state_text` gives it. A layer not caught
/// up over its base's new revision answers the catch-up guidance (`stale_layer_answer`) with no completeness line; a
/// store error is the `tool_failure` `read_one_state` gives.
pub fn answer_in_one_state_caught_up(
    project: &IndexedProject,
    fresh_sync: Option<&dyn FreshSync>,
    read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    match read_caught_up(project, false, fresh_sync, read) {
        Ok((outcome, stale)) => one_state_text(outcome, &stale),
        Err(failure) => failure,
    }
}
