//! What the open-project table holds for one project.

use std::any::Any;
use std::path::Path;

/// One open project: the tools lane's `IndexedProject`, or the stand-in `FakeProject`. Closing is
/// dropping: the table drops its reference when it lets go, and the handle closes when the last call using it
/// has finished with it, so a close never pulls a project from under a running call.
///
/// `Any` is a supertrait so a caller can reach the concrete handle through `project_as_any` and a downcast,
/// without each implementation writing an `as_any` method; it requires every implementation to be `'static`.
pub trait ProjectHandle: Any + Send + Sync {
    /// The canonical root the project was opened for.
    fn root(&self) -> &Path;
}
