//! Slot for coordinating process-spawning tests within the tests/cli binary only.
//! Server tests run alone so short spawns cannot starve their reply waits; short spawns share the slot.

use std::sync::RwLock;

static PROCESSES: RwLock<()> = RwLock::new(());

/// Coordinates process-spawning tests in the tests/cli binary only, not other test binaries.
/// `alone` holds the write side, excluding all other holders; otherwise tests share the read side.
/// Bind it to a named local as the test's FIRST statement (`let _slot = process_slot(..);`, never `_`)
/// so it drops after the fixtures. Helpers never take it: std's RwLock is not reentrant.
#[must_use]
pub(crate) fn process_slot(alone: bool) -> impl Sized {
    crate::hold_slot::hold_slot(&PROCESSES, alone)
}
