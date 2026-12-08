//! The program's version-control system: the one place that chooses which `Vcs` answers.

use ccvcslib::{GitVcs, Vcs};

/// The `Vcs` the program asks every version-control question of. This is the one choice point (SPEC rule 19): another
/// implementation is added here, and the code that calls it only sees `impl Vcs`. Today it is ccvcslib's git
/// implementation under its default (Lifecycle) environment policy.
pub fn default_vcs() -> impl Vcs {
    GitVcs::default()
}
