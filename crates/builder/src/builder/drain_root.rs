//! `drain_root`: wait for every job that names a root (4fdda779 service.ts:125-126; queue.ts:132-142).

use std::path::Path;
use std::time::Duration;

use super::root_key::root_key;
use super::service_shared::ServiceShared;

/// The recheck under the service's change announcements, which bounds a missed one.
const RECHECK: Duration = Duration::from_secs(1);

/// Returns once no job running or waiting in this builder names `root`, as its own or among its `also_roots`
/// (`BuilderQueue::has_job_of`). Other roots' jobs do not hold it, nor do waiting jobs of a closed queue, which the
/// next builder runs.
pub(super) fn drain_root(shared: &ServiceShared, root: &str) {
    let key = root_key(Path::new(root));
    let mut state = shared.lock();
    while state.queue.has_job_of(&key) {
        state = shared.wait(state, RECHECK);
    }
}
