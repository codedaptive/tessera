//! Whether a root may take the copy-in path (an index seeded from a sibling worktree).
//! Proved by zit_registered_base_refuses_copy_in and zit_copy_in_applies_without_a_base in
//! crates/tessera/tests/sync/builder_register_project.rs.

use super::layer_path;
use shared::git::canonical_path;
use std::path::Path;

/// False whenever the root (by its canonical path) has a layer file, parsed or not, or whether it exists cannot be
/// told: a root registered over a base (spec rule 11) never takes the copy-in path. True only when no layer file
/// exists. `register_project` leaves a layer file it cannot read in place, writes a layer before the record and
/// removes only the layer it has just written, when the drop of the index that layer replaces fails;
/// `unregister_project` removes the record, then the layer; so a failure between two steps leaves a layer file in
/// place and this false.
pub fn copy_in_applies(state_dir: &Path, root: &Path) -> bool {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    matches!(layer_path(state_dir, &canonical).try_exists(), Ok(false))
}
