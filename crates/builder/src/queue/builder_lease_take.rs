//! `BuilderLease::take`: guard one queue in-process and heartbeat its Kit lease.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{mpsc, Arc, LazyLock, Mutex};
use std::time::Duration;

use queuekit::{wall_now_secs, DrainLease};

use super::builder_lease::BuilderLease;
use super::builder_stream::builder_stream;
use super::new_job_id::new_job_id;
use super::{BuilderQueueError, BUILDER_LEASE_TTL};

// One third of the TTL, matching the Kit's own 5 s heartbeat / 15 s TTL ratio.
const BUILDER_LEASE_HEARTBEAT: Duration = Duration::from_secs(1);

impl BuilderLease {
    /// Take the drain lease only if neither this process nor a fresh foreign lease holds the queue.
    /// `queue_file` must already exist; its canonical path identifies aliases of the same queue.
    pub(super) fn take(queue_file: &Path) -> Result<Option<BuilderLease>, BuilderQueueError> {
        static HELD: LazyLock<Mutex<HashSet<std::path::PathBuf>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
        let key = queue_file.canonicalize().map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
        if !HELD.lock().unwrap_or_else(|err| err.into_inner()).insert(key.clone()) {
            return Ok(None);
        }
        // The guard also removes the registration on every error after insertion.
        let mut guard = BuilderLease { key, held: &HELD, stop: None, thread: None };
        let lease = Arc::new(DrainLease::with_ttl(
            guard.key.parent().ok_or_else(|| BuilderQueueError::InvalidPath { path: queue_file.to_path_buf() })?,
            &builder_stream().0,
            format!("pid-{}-{}", std::process::id(), new_job_id("")),
            BUILDER_LEASE_TTL.as_secs_f64(),
        ));
        if !lease.try_acquire(wall_now_secs()) {
            return Ok(None);
        }
        let (stop, receive_stop) = mpsc::channel();
        let heartbeat_lease = lease.clone();
        match std::thread::Builder::new().name("builder-lease".into()).spawn(move || {
            while matches!(receive_stop.recv_timeout(BUILDER_LEASE_HEARTBEAT), Err(mpsc::RecvTimeoutError::Timeout)) {
                heartbeat_lease.heartbeat(wall_now_secs());
            }
            heartbeat_lease.release();
        }) {
            Ok(thread) => {
                guard.stop = Some(stop);
                guard.thread = Some(thread);
                Ok(Some(guard))
            }
            Err(err) => {
                lease.release();
                Err(BuilderQueueError::Kit(err.to_string()))
            }
        }
    }
}
