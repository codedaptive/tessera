//! Waiting for the catch-up a machine server's builder runs when it first holds a root, before an answer is compared.
//!
//! A catch-up is queued only when the builder opens a hold on a root (`crates/builder/src/builder/open_job.rs`), and
//! only a tool-form call holds one: `codegraph/cliToolCall` reaches the server's ensure gate
//! (`crates/server-host/src/protocol/seed_worktree_index.rs`), which has the builder hold the call's index root. A
//! CLI-only command (`codegraph/cliCommand`: `files`, `callers`, `impact` and the others registered in
//! `crates/cli/src/registry/tool_registry.rs`) answers from the server's open-project table and never asks the
//! builder to hold the root, so it queues none. The tests therefore prime each fresh server with `suspects`, a
//! tool-form call, and wait here for that catch-up to end before they read an answer.
//!
//! The wait reads the builder's own record of the job: the `job end catch-up <root> ok` line it writes to
//! `builder.log` when a catch-up job ends without failing, whatever the job wrote to the index. A catch-up that writes no row may
//! leave the index's write count where it was, so that count cannot tell the wait the job has ended. It waits on that
//! record, not on time.
//! No sibling test: test support for the CLI ZITs, which prove it by reading through it.

use std::path::Path;
use std::time::{Duration, Instant};

use crate::catch_up_ends::catch_up_ends;

/// How long `wait_for_catch_up` polls before it fails the test. It guards against a catch-up that never ends and
/// measures nothing: the fixtures' catch-ups re-extract nothing.
const CATCH_UP_BOUND: Duration = Duration::from_secs(20);

/// The pause between two reads of the builder's log.
const POLL: Duration = Duration::from_millis(20);

/// How many of the log's last lines the failure shows.
const SHOWN_LINES: usize = 20;

/// Waits until the builder whose state folder is `state` has recorded more catch-up ends on `root` than `before`
/// (`catch_up_ends`, read before the call that holds the root). Panics past `CATCH_UP_BOUND`, naming the root, the
/// state folder and the log's last lines.
pub(crate) fn wait_for_catch_up(state: &Path, root: &Path, before: usize) {
    let deadline = Instant::now() + CATCH_UP_BOUND;
    while catch_up_ends(state, root) <= before {
        if Instant::now() >= deadline {
            let log = std::fs::read_to_string(state.join("builder.log")).unwrap_or_default();
            let lines: Vec<&str> = log.lines().collect();
            panic!(
                "no catch-up of {} ended within {CATCH_UP_BOUND:?} (ends before the call: {before}); state {}; builder.log ends:\n{}",
                root.display(),
                state.display(),
                lines[lines.len().saturating_sub(SHOWN_LINES)..].join("\n")
            );
        }
        std::thread::sleep(POLL);
    }
}
