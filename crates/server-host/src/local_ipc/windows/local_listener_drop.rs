//! `Drop` for `LocalListener` on Windows.

use super::LocalListener;
use std::sync::PoisonError;

impl Drop for LocalListener {
    /// Cancels the waiting instance's pending connect and waits for the kernel to let go of its OVERLAPPED
    /// before the instance and the OVERLAPPED are freed.
    fn drop(&mut self) {
        self.pending
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .cancel();
    }
}
