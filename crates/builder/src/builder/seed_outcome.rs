//! `SeedOutcome`: what a `seedWorktree` request answered (Tessera's own: the fork at pin 4fdda779
//! has no such request).

use serde::{Deserialize, Serialize};

/// The answer to an explicit seed of a worktree from its nearest indexed sibling worktree, written as
/// `{ "kind": ... }` with the variant's fields beside it. A seed never falls back to a cold build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SeedOutcome {
    /// `{"kind":"seeded","root"}`: the worktree `root` now has an index copied from a sibling worktree.
    Seeded { root: String },
    /// `{"kind":"alreadyIndexed","root"}`: `root` has an index that is not an abandoned one (`is_abandoned_index`),
    /// its own or one another process or build gave it meanwhile; nothing was copied by this request.
    AlreadyIndexed { root: String },
    /// `{"kind":"noSibling"}`: nothing to copy: the path is not a folder, the folder is outside git, no sibling
    /// worktree has an index that may be seeded from, or the copy-in path does not apply to it.
    NoSibling,
    /// `{"kind":"failed","message"}`: the seed could not be made, and `message` says why.
    Failed { message: String },
}
