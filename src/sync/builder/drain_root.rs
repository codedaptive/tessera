//! Wait for every job that names a root (4fdda779 service.ts:125-126; queue.ts:132-142).

use std::path::Path;
use std::time::Duration;

use super::root_key::root_key;
use super::service_shared::ServiceShared;

// A fallback recheck accompanies notifications, as with release_root.
const RECHECK: Duration = Duration::from_secs(1);

/// Other roots do not delay this wait; closed waiting jobs no longer run in this builder.
pub(super) fn drain_root(shared: &ServiceShared, root: &str) {
    let key = root_key(Path::new(root));
    let mut state = shared.lock();
    while state.queue.has_job_of(&key) {
        state = shared.wait(state, RECHECK);
    }
}
