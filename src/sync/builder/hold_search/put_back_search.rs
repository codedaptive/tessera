//! `put_back_search`: return a sync job's search sidecar writer to its hold.

use super::super::service_shared::ServiceShared;
use crate::tools::search::corpus::SearchWriter;

/// Returns `writer` to the hold of `key` and `generation` it was taken from (`sync_job`), unless that hold was
/// released (or replaced) meanwhile: then the writer is dropped here, closing it, once the service's lock is let go.
pub(in crate::sync::builder) fn put_back_search(
    shared: &ServiceShared,
    key: &str,
    generation: u64,
    writer: Option<SearchWriter>,
) {
    let mut state = shared.lock();
    let unused = match state.hold_mut(key, generation).filter(|hold| !hold.closed) {
        Some(hold) => {
            hold.search = writer;
            None
        }
        None => writer,
    };
    drop(state);
    drop(unused);
}
