//! Registering a root (fork 4fdda779 project-registry.ts:261-283).

use super::{register_project_with, RegisterOptions, RegisteredProject};
use crate::seed::discard_replaced_index;
use std::io;
use std::path::Path;

/// `register_project_with`, dropping a replaced index with `discard_replaced_index`: it takes the root's
/// `rebuild.pid` and `writer.pid` for the drop, so a first registration over a base, when the root has an index, while
/// a live process holds either lock (or while this process does) fails WouldBlock, with the layer it wrote removed and
/// no record written.
/// Registers `root` or updates its record by `opts` and returns the record written; `opts.kind` and `opts.base` go to
/// the root's layer record, fixed once written. The base is taken as given; `register_project_over` is the
/// registration that checks it.
pub fn register_project(
    state_dir: &Path,
    root: &Path,
    opts: &RegisterOptions,
) -> io::Result<RegisteredProject> {
    register_project_with(state_dir, root, opts, &|root| discard_replaced_index(root, None))
}
