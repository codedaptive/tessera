//! `RunningBuilder`: the builder child the client has now.

use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// The live child: its pid, the generation that tells its messages and its exit from an earlier child's, the write
/// end of its stdin (taken by `stop`, which closes the pipe once no request is writing), and when it started (for
/// the backoff's stable-run reset).
pub(super) struct RunningBuilder {
    pub(super) pid: u32,
    pub(super) generation: u64,
    pub(super) stdin: Option<Arc<Mutex<Box<dyn Write + Send>>>>,
    pub(super) started_at: Instant,
}
