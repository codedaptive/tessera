//! `ClientState`: what the builder client knows, behind one lock.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use super::build_ask::BuildAsk;
use super::running_builder::RunningBuilder;
use ::builder::BuilderFreshness;
use ::index::IndexProgress;
use ::watch_sync::WatchSyncError;

/// One request's answer: `None` while it waits, then the reply's result or the failure (the builder exited, the
/// client stopped). The waiting caller takes it out.
pub(super) type Answer = Option<Result<Option<serde_json::Value>, WatchSyncError>>;

/// The fork's `BuilderClient` fields. `held`, `building` and `fresh` are keyed by canonical root and folder
/// (`client_key`, SPEC rule 39); `held` keeps the root as the builder named it and the folder as the call named it,
/// to ask for again after a restart; `building` is oldest first.
pub(super) struct ClientState {
    pub(super) child: Option<RunningBuilder>,
    /// The builder has said `ready` and has not exited.
    pub(super) up: bool,
    pub(super) stopping: bool,
    /// The last child's generation; each spawn takes the next.
    pub(super) generation: u64,
    /// The next restart's wait (see `schedule_restart`).
    pub(super) backoff: Duration,
    /// When the next builder is started, while none runs.
    pub(super) restart_at: Option<Instant>,
    pub(super) next_id: u64,
    pub(super) pending: HashMap<u64, Answer>,
    pub(super) held: HashMap<(String, Option<String>), (String, Option<String>)>,
    pub(super) building: Vec<((String, Option<String>), BuildAsk)>,
    pub(super) fresh: HashMap<(String, Option<String>), BuilderFreshness>,
    /// The progress pushed for each request whose caller takes it (`client_rpc_with_progress` registers the
    /// request), oldest first, not yet handed to that caller.
    pub(super) progress: HashMap<u64, Vec<IndexProgress>>,
}

impl ClientState {
    /// No child yet, the backoff at its first wait.
    pub(super) fn new(restart_min: Duration) -> ClientState {
        ClientState {
            child: None,
            up: false,
            stopping: false,
            generation: 0,
            backoff: restart_min,
            restart_at: None,
            next_id: 1,
            pending: HashMap::new(),
            held: HashMap::new(),
            building: Vec::new(),
            fresh: HashMap::new(),
            progress: HashMap::new(),
        }
    }
}
