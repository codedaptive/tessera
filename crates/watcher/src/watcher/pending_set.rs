//! `PendingSet`: the changes seen since the last change set was emitted.

use std::collections::BTreeMap;

/// Each changed source path (root-relative) with whether its first event in this burst was a create, plus the
/// request for a full rescan. Emptied by `take` when the burst is emitted.
#[derive(Debug, Default)]
pub(super) struct PendingSet {
    pub(super) paths: BTreeMap<String, bool>,
    pub(super) full_rescan: bool,
}
