//! `answer_in_one_state_caught_up`: a tool's text answer read in one state of the index, caught up once first when
//! the read used a stale file.

use ::server_core::protocol::{FreshSync, ToolResult};

use super::one_state_answer::OneStateAnswer;
use super::one_state_text::one_state_text;
use super::read_one_state::read_one_state;
use super::xiu::catch_up;
use crate::project::IndexedProject;

/// Reads `read` in one state of `project`'s index with its stale used files (`read_one_state`, SPEC-codegraph-server
/// rule 54). When that read settled with a used file that differs on disk and `fresh_sync` is lent, the root is caught
/// up once (`catch_up`, rule 55) and `read` runs once more; that second read is answered with its own stale files, so
/// a file the catch-up did not bring level is still listed stale. Otherwise the first read is answered, with no sync,
/// as `answer_in_one_state` answers it. Either answer is `one_state_text`'s; a store error is the `tool_failure`
/// `read_one_state` gives.
pub fn answer_in_one_state_caught_up(
    project: &IndexedProject,
    fresh_sync: Option<&dyn FreshSync>,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    let (outcome, stale) = match read_one_state(project, &mut read) {
        Ok(first) => first,
        Err(failure) => return failure,
    };
    let Some(fresh_sync) = fresh_sync.filter(|_| !stale.is_empty()) else {
        return one_state_text(outcome, &stale);
    };
    catch_up(project, fresh_sync);
    match read_one_state(project, &mut read) {
        Ok((outcome, stale)) => one_state_text(outcome, &stale),
        Err(failure) => failure,
    }
}
