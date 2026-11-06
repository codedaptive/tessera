//! `BuilderClient`'s drop: a dropped client stops its builder.

use super::BuilderClient;

impl Drop for BuilderClient {
    /// `stop`: the builder's stdin closes and it exits after its grace; nothing restarts it.
    fn drop(&mut self) {
        self.stop();
    }
}
