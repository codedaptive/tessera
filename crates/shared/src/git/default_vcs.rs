//! The choice point for the program's version-control system, which the shared helpers use.

use ccvcslib::{GitVcs, Vcs};

/// The `Vcs` the shared helpers ask their version-control questions of. It is meant as the choice point (SPEC rule 19):
/// another implementation is added here and in `default_vcs_under`, its bounded form, and the code that calls either
/// only sees `impl Vcs`. It returns ccvcslib's `GitVcs` under its default (Lifecycle) environment policy.
pub fn default_vcs() -> impl Vcs {
    GitVcs::default()
}
