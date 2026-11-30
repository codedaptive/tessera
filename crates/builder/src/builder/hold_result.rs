//! `HoldResult`: what holding a root came to (the fork's `HoldResult`).

/// `Held`: the `open` job ran (the root is this process's to write, or another live process owns it and the
/// retry takes over); `Opening`: the open wait ran out first and the open carries on in the queue; `Rebuilding`:
/// a rebuild holds the root (another live process's `rebuild.pid`), or its seed, cold build or discard is under way
/// here (`building`), so nothing was opened (`hold_root` refuses it); `Failed`: the index could
/// not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum HoldResult {
    Held,
    Opening,
    Rebuilding,
    Failed(String),
}
