//! `release_root`: the `release` request (the fork's `HolderSet.release` and `teardown`).

use super::release_hold::release_hold;
use super::service_shared::ServiceShared;

/// Drops the hold of `root` and returns after, so another process can take the slot: `release_hold` with
/// `writer.pid` freed when it was this process's. A root not held returns at once; one already being released is
/// waited for.
pub(super) fn release_root(shared: &ServiceShared, root: &str) {
    release_hold(shared, root, true);
}
