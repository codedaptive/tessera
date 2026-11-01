//! `with_indexed_project`: the seam from the server's `ProjectHandle` to the tools' `IndexedProject`.
//!
//! TODO(as_any): `ProjectHandle` has only `root()`, so a tool cannot downcast the handle `OpenProjects::open` gives
//! it. Until the server lane adds `fn as_any(&self) -> &dyn std::any::Any` to the trait (and this crate's
//! `ProjectHandle for IndexedProject` returns `self`), `open_indexed_project` remembers every project it opens here,
//! weakly, and a handle is matched to its project by address. Once `as_any` is there, the body of
//! `with_indexed_project` becomes `handle.as_any().downcast_ref::<IndexedProject>().map(answer)`, and the
//! remembering (this file's static and `remember_indexed_project`, and its call in `open_indexed_project`) goes.

use std::sync::{Arc, Mutex, PoisonError, Weak};

use crate::server::projects::ProjectHandle;

use super::indexed_project::IndexedProject;

/// Every project `open_indexed_project` opened that may still be alive. Weak, so the table's close (dropping its
/// reference) still closes the project; dead entries are pruned on each open.
static OPENED: Mutex<Vec<Weak<IndexedProject>>> = Mutex::new(Vec::new());

/// Remember `project` so `with_indexed_project` finds it from its handle.
pub(super) fn remember_indexed_project(project: &Arc<IndexedProject>) {
    let mut opened = OPENED.lock().unwrap_or_else(PoisonError::into_inner);
    opened.retain(|weak| weak.strong_count() > 0);
    opened.push(Arc::downgrade(project));
}

/// `answer` applied to the `IndexedProject` behind `handle`, or `None` when the handle is not one
/// (`open_indexed_project` did not open it: another opener's project, such as the server's stand-in).
///
/// The handle is matched by the address of the value it points to, which is the project's own while the handle is
/// alive (an `Arc<IndexedProject>` turned into an `Arc<dyn ProjectHandle>` keeps its allocation); a weak entry keeps
/// its allocation too, so no other value can take that address while it is listed.
pub fn with_indexed_project<R>(
    handle: &dyn ProjectHandle,
    answer: impl FnOnce(&IndexedProject) -> R,
) -> Option<R> {
    let address = handle as *const dyn ProjectHandle as *const ();
    let project = OPENED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .find(|weak| weak.as_ptr() as *const () == address)
        .and_then(Weak::upgrade)?;
    Some(answer(&project))
}
