//! `release_root`: the `release` request (the fork's `HolderSet.release` and `teardown`).

use std::path::Path;

use super::hold_key::HoldKey;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;

/// Drops the hold of `root`'s index in `folder` (None: the default folder) and returns after, so another process can
/// take the slot: `release_hold` with that folder's `writer.pid` freed when it was this process's. The root's holds in
/// other folders stay held (SPEC rule 39). A hold that does not exist returns at once; one already being released is
/// waited for.
pub(super) fn release_root(shared: &ServiceShared, root: &str, folder: Option<&str>) {
    release_hold(shared, &HoldKey::of(Path::new(root), folder), true);
}
