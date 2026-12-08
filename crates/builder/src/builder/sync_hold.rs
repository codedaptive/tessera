//! `SyncHold`: what a `sync` or `syncPaths` request does with the hold it finds for its root.

/// The `sync` and `syncPaths` requests' reading of a root's hold: sync the held root under its `generation`;
/// for a root another process owns, `sync` answers no result, since that process syncs it, and `syncPaths` fails
/// with `LockUnavailable`; fail with `NotHeld` for a root the builder does not hold; or wait for a hold still
/// opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SyncHold {
    Sync { generation: u64 },
    Foreign,
    NotHeld,
    Wait,
}
