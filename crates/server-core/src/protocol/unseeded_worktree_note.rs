//! The fork's guidance for a git worktree that could not be given its own index.

use crate::shared::PROGRAM_NAME;
use std::path::Path;

/// Name both the requested path and its worktree: an interior path is not itself a worktree root.
pub(super) fn unseeded_worktree_note(project_path: &Path, worktree: &Path) -> String {
    format!(
        "The project at {} isn't indexed with codegraph yet: it is in the git worktree ({}), \
         which has no index of its own, and codegraph could not give it one (the copy from another worktree of its \
         repository failed, the build failed, or automatic indexing is off), so codegraph cannot query it \
         now. Use your built-in tools (Read/Grep/Glob) for that codebase \
         meanwhile. The next codegraph call here tries again where it can: a failed copy is retried on the \
         next call. If it keeps failing, the user can run '{PROGRAM_NAME} init' in a \
         worktree of this repository to index it by hand.",
        project_path.display(),
        worktree.display()
    )
}
