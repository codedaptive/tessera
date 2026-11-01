//! `new_job_id`: a fresh id for a job in the queue file.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

/// 32 lowercase hex characters (QueueKit's job id form): a hash of this process, the wall clock's nanoseconds, a
/// per-process counter and `root`. The counter alone keeps ids apart within a process; the process id and the
/// time keep them apart from the ids a builder that ran before wrote into the same file. The id is never used for
/// order (the queue's clock is), so the wall clock is read here directly.
pub(super) fn new_job_id(root: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let digest = Sha256::digest(format!("{}:{nanos}:{n}:{root}", std::process::id()));
    digest[..16].iter().map(|b| format!("{b:02x}")).collect()
}
