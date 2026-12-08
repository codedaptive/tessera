//! `claim_init_root`: reserve a root for an `init` before anything of it is touched.

use std::path::Path;

use super::hold_key::HoldKey;
use super::init_claim::InitClaim;
use super::service_shared::ServiceShared;
use crate::folder::is_rebuild_in_progress_in;

/// Under one lock: `key` already in `building` is `UnderWay`; a rebuild in progress at `root` in `key`'s folder is
/// `RebuildHeld`;
/// otherwise `key` goes into `building`, the change is announced, and the answer is `Claimed`. Holding the lock from
/// the check to the insert means no `ensure` can queue a cold build of the root while `init` looks at its folder.
pub(super) fn claim_init_root(shared: &ServiceShared, root: &Path, key: &HoldKey) -> InitClaim {
    let mut state = shared.lock();
    if state.building.contains(key) {
        return InitClaim::UnderWay;
    }
    if is_rebuild_in_progress_in(root, key.folder.as_deref()) {
        return InitClaim::RebuildHeld;
    }
    state.building.insert(key.clone());
    drop(state);
    shared.notify();
    InitClaim::Claimed
}
