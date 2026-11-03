//! `BuilderClientTimings`: the waits of the server's builder client.

use std::time::Duration;

/// The fork's client constants (`client.ts`), each a field so a test can shorten it. `Default` gives the fork's
/// values, the up wait lengthened to cover a dead builder's queue lease.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuilderClientTimings {
    /// The first wait before a restart, doubled per quick failure up to `restart_max`.
    pub restart_min: Duration,
    pub restart_max: Duration,
    /// A builder that ran this long before it exited starts the next backoff over from `restart_min`.
    pub stable_run: Duration,
    /// How long a request waits for a builder that is starting or restarting before it answers as failed.
    pub up_wait: Duration,
    /// The longest an `ensure` waits for its answer once sent: only a wedged builder takes this long, since the
    /// builder bounds its own waits.
    pub ensure_timeout: Duration,
    /// How long `stop` waits for the builder to exit once its stdin is closed.
    pub stop_wait: Duration,
}
