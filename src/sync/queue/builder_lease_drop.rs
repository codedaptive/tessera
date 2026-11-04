//! `BuilderLease::drop`: release the Kit lease before allowing another local open.

use super::builder_lease::BuilderLease;

impl Drop for BuilderLease {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self.held.lock().unwrap_or_else(|err| err.into_inner()).remove(&self.key);
    }
}
