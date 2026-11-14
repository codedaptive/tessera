//! `fresh_checkpoint`: the checkpoint a `--fresh` wait reports (fork 4fdda779 checkpoint.ts:340-342, checkpointOf).

use super::fresh_outcome::FreshOutcome;
use ::repo_state::Vcs;
use ::tool_support::checkpoint::{read_checkpoint, AnswerCheckpoint};
use std::path::Path;

/// `read_checkpoint` with the wait's last pending count, plus its time waited, bound and sync error; `fresh` is
/// still `pending == Some(0)`.
pub(crate) fn fresh_checkpoint(root: &Path, vcs: &dyn Vcs, outcome: &FreshOutcome) -> AnswerCheckpoint {
    AnswerCheckpoint {
        waited_ms: outcome.waited_ms,
        timed_out: outcome.timed_out,
        sync_error: outcome.sync_error.clone(),
        ..read_checkpoint(root, vcs, || outcome.pending)
    }
}
