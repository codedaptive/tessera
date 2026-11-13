//! Whether a root may take the copy-in path (an index seeded from a sibling worktree).

use std::path::Path;

/// True: every root may take the copy-in path. This is the R-24 seam: overlay work order D makes it false for a
/// folder registered over a base (spec rule 11, S-114 (1)), so such a folder never takes the copy-in path. Until
/// then the registry records no base, so there is nothing to read here.
pub fn copy_in_applies(_state_dir: &Path, _root: &Path) -> bool {
    true
}
