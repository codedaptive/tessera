//! `fresh_checkpoint`: the `fresh: true` wait on an open project, run before the tool answers (fork 4fdda779
//! src/mcp/tools.ts:3737-3746).

use std::time::{Duration, Instant};

use ::repo_state::GitVcs;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, FreshSyncError};

use super::{checkpoint_of_wait, measure_pending, resolve_fresh_timeout_ms, wait_for_fresh, AnswerCheckpoint};
use crate::project::IndexedProject;

/// The fork's pause between sync rounds while files stay pending (checkpoint.ts:52).
const POLL_MS: u64 = 250;

/// `wait_for_fresh` over the project's pending count and `fresh_sync`'s sync of the project root, bounded by
/// `CODEGRAPH_FRESH_TIMEOUT_MS`, on the wall clock; with no handle it only measures, as a read-only session.
pub fn fresh_checkpoint(project: &IndexedProject, fresh_sync: Option<&dyn FreshSync>) -> AnswerCheckpoint {
    let root = ProjectHandle::root(project);
    let started = Instant::now();
    let mut sync_root = fresh_sync.map(|handle| move |_: Duration| handle.sync_now(root));
    let wait = wait_for_fresh(
        &mut || measure_pending(project),
        sync_root
            .as_mut()
            .map(|sync| sync as &mut dyn FnMut(Duration) -> Result<usize, FreshSyncError>),
        resolve_fresh_timeout_ms(std::env::var("CODEGRAPH_FRESH_TIMEOUT_MS").ok().as_deref()),
        POLL_MS,
        &|| u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        &mut |ms| std::thread::sleep(Duration::from_millis(ms)),
    );
    checkpoint_of_wait(root, &GitVcs::default(), wait)
}
