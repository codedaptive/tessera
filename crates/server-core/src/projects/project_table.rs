//! The state behind `OpenProjects`' lock.

use super::OpenProject;

/// The open projects in last-use order (the least recently used first, so idle ones lead), and whether the
/// table is closed for good.
#[derive(Default)]
pub(super) struct ProjectTable {
    pub(super) rows: Vec<OpenProject>,
    pub(super) closed: bool,
}
