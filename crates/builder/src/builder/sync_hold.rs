//! `SyncHold`: what a `sync` request does with the hold it finds for its root.

/// The `sync` request's reading of a root's hold (S-139): sync the held root under its `generation`; answer 0 for a
/// root another process owns, since that process syncs it; fail with `NotHeld` for a root the builder does not hold;
/// or wait for a hold still opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SyncHold {
    Sync { generation: u64 },
    Foreign,
    NotHeld,
    Wait,
}
