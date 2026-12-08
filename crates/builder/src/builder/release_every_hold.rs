//! `release_every_hold`: let go of a root's holds in every folder, for a root that is gone.

use std::path::Path;

use super::release_hold::release_hold;
use super::root_key::root_key;
use super::service_shared::ServiceShared;

/// Drops every hold of `root` (any spelling of it), whatever its folder, one at a time with `release_hold`, each
/// folder's `writer.pid` freed when it was this process's: the release a teardown of a gone root asks for, whose
/// registry record names no folder. A root with no hold returns at once.
pub(super) fn release_every_hold(shared: &ServiceShared, root: &str) {
    let root = root_key(Path::new(root));
    let keys: Vec<_> = shared.lock().holds.keys().filter(|key| key.root == root).cloned().collect();
    for key in keys {
        release_hold(shared, &key, true);
    }
}
