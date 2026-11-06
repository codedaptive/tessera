//! `with_indexed_project`: the seam from the server's `ProjectHandle` to the tools' `IndexedProject`.

use ::server_core::projects::project_as_any;
use ::server_core::projects::ProjectHandle;

use super::indexed_project::IndexedProject;

/// `answer` applied to the `IndexedProject` behind `handle`, or `None` when the handle is not one
/// (`open_indexed_project` did not open it: another opener's project, such as the server's stand-in). The handle
/// is downcast through `project_as_any`.
pub fn with_indexed_project<R>(
    handle: &dyn ProjectHandle,
    answer: impl FnOnce(&IndexedProject) -> R,
) -> Option<R> {
    project_as_any(handle)
        .downcast_ref::<IndexedProject>()
        .map(answer)
}
