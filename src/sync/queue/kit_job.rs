//! `kit_job`: a builder job as a QueueKit job.

use queuekit::{Job, JobId, HLC};
use serde_json::Map;

use super::builder_stream::builder_stream;
use super::{BuilderQueueError, QueuedJob};

/// QueueKit's priority for a SYNC-class and a COLD-class job (lower runs first in the Kit's spec). QueueKit's
/// claim orders by stamp alone and the queue orders jobs itself (`pick_next`), so these only label the rows.
const SYNC_PRIORITY: i32 = 10;
const COLD_PRIORITY: i32 = 50;

/// `job` as the Kit stores it: its id, the builder stream, `stamp` as the submission time (the claim's order),
/// and the job as JSON for the payload. A job that cannot be written as JSON is a `Kit` error (serde_json gives
/// none for a `QueuedJob`'s strings, numbers and kind, but the call can fail in general).
pub(super) fn kit_job(job: &QueuedJob, stamp: HLC) -> Result<Job, BuilderQueueError> {
    let payload = serde_json::to_vec(job).map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
    Ok(Job {
        id: JobId(job.id.clone()),
        stream_id: builder_stream(),
        submitted_at: stamp,
        priority: if job.kind.is_cold() { COLD_PRIORITY } else { SYNC_PRIORITY },
        payload,
        extensions: Map::new(),
    })
}
