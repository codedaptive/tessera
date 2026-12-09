//! `read_moved_caught_up`: a tool's read in one state of the index, caught up once first when the read used a stale
//! file or the folder's revision moved.
//! No sibling test: it reads a real store and runs the real `Vcs`. The node rows of
//! `crates/tessera/tests/tools/tool_source_branch_switch.rs` prove it.

use ::server_core::protocol::{FreshSync, ToolResult};

use super::one_state_answer::OneStateAnswer;
use super::read_one_state_moved::{read_one_state_moved, MovedRead};
use super::xiu::catch_up;
use crate::project::IndexedProject;

/// Reads `read` in one state of `project`'s index with its stale files and the folder's revision move
/// (`read_one_state_moved`, SPEC-codegraph-server rules 54 and 55). When that read settled with a stale file or a
/// moved revision and `fresh_sync` is lent, the root is caught up once (`catch_up`) and `read` runs once more; that
/// second read is given with its own stale files and move, so a file or revision the catch-up did not bring level is
/// still answered as such. Otherwise the first read is given, with no sync. A layer not caught up over its base's new
/// revision answers `stale_layer_answer`'s guidance, its completeness only when `judged`; a store error is a
/// `tool_failure`.
pub fn read_moved_caught_up(
    project: &IndexedProject,
    judged: bool,
    fresh_sync: Option<&dyn FreshSync>,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> Result<MovedRead, ToolResult> {
    let first = read_one_state_moved(project, judged, &mut read)?;
    let Some(fresh_sync) = fresh_sync.filter(|_| !first.1.is_empty() || first.2.is_some()) else {
        return Ok(first);
    };
    catch_up(project, fresh_sync);
    read_one_state_moved(project, judged, &mut read)
}
