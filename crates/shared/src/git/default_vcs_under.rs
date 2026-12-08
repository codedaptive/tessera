//! The bounded form of the program's version-control choice: the same `Vcs` with each call under a caller's control.

use ccvcslib::{CallControl, GitVcs, Vcs};

/// The bounded form of `default_vcs` (SPEC rule 19 choice point): the same ccvcslib `GitVcs` under its default
/// (Lifecycle) environment policy, with each call under `control` (its deadline counted from the moment each call
/// starts, its handle checked while the call runs).
pub fn default_vcs_under(control: CallControl) -> impl Vcs {
    GitVcs::default().under(control)
}
