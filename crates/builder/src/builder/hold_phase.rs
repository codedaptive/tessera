//! `HoldPhase`: where a held root's writable open stands.

use std::time::Instant;

/// A hold's open: its `open` job is queued or running; it ran and the root is this process's to write; another
/// live process owns `writer.pid`, so the hold serves no writes and tries again at `next_try`; or the open failed
/// (the message is the caller's answer, and the hold is dropped by the next hold of the root).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum HoldPhase {
    Opening,
    Held,
    Foreign { next_try: Instant },
    Failed(String),
}
