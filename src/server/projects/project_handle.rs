//! What the open-project table holds for one project.

use std::path::Path;

/// One open project: the store lane's index handle once it exists, `FakeProject` until then. Closing is
/// dropping: the table drops its reference when it lets go, and the handle closes when the last call using it
/// has finished with it, so a close never pulls a project from under a running call.
pub trait ProjectHandle: Send + Sync {
    /// The canonical root the project was opened for.
    fn root(&self) -> &Path;
}
