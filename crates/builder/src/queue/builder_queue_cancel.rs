//! `BuilderQueue::cancel`: drop a project's waiting jobs.

use queuekit::ObservationStatus;

use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    /// Drop every waiting job of `root` (a released project) and return how many. A job of `root` that is running
    /// is not interrupted, as in the fork, but its failure is no longer retried. Every dropped job is finished in
    /// the queue file; when one cannot be, the rest still are and the first error is returned (that row stays
    /// claimed, so the next builder to open the file runs its job).
    pub fn cancel(&mut self, root: &str) -> Result<usize, BuilderQueueError> {
        if self.running.as_ref().is_some_and(|job| job.root == root) {
            self.running_cancelled = true;
        }
        let (dropped, kept) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition::<Vec<_>, _>(|job| job.root == root);
        self.waiting = kept;
        let mut first_error = None;
        for job in &dropped {
            if let Err(err) = self.retire(&job.id, ObservationStatus::DoneWithConcerns) {
                first_error.get_or_insert(err);
            }
        }
        first_error.map_or(Ok(dropped.len()), Err)
    }
}
