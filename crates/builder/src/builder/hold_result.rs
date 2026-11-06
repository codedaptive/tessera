//! `HoldResult`: what holding a root came to (the fork's `HoldResult`).

/// `Held`: the `open` job ran (the root is this process's to write, or another live process owns it and the
/// retry takes over); `Opening`: the open wait ran out first and the open carries on in the queue; `Rebuilding`:
/// another process holds `rebuild.pid`, so nothing was opened; `Failed`: the index could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum HoldResult {
    Held,
    Opening,
    Rebuilding,
    Failed(String),
}
