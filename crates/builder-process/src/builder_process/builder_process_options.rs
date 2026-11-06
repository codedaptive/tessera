//! `BuilderProcessOptions`: what `run_builder` is started with.

use std::sync::Arc;
use std::time::Duration;

use crate::sync::BuilderServiceOptions;

/// The builder service's options and the process's own waits. `BuilderProcessOptions::new` gives the real
/// settings for a state folder; a test shortens the waits.
#[derive(Clone)]
pub struct BuilderProcessOptions {
    /// The service's options; `service.state_dir` is the machine state folder the process claims. Its `send` is
    /// replaced by `run_builder`, which writes each message as a line on stdout.
    pub service: BuilderServiceOptions,
    /// How long the running job gets before bounded hold teardown when the pipe closes and the stop source reads
    /// false. A watched signal or a true source read on close gives zero grace (fork: 4fdda779 main.ts:170-172).
    pub exit_grace: Duration,
    /// A polled stop source; `None` shares process SIGTERM/SIGINT handlers until the last such run returns.
    pub stop_signal: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    /// How long a start waits for a dead builder's queue lease to lapse (see `start_service`).
    pub queue_busy_wait: Duration,
    /// How often a start retries the queue while that lease holds.
    pub queue_retry: Duration,
}
