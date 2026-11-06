//! `BuilderOnDemand`: the index builder of a server process, started by the first call that needs it.

use super::builder_slot::BuilderSlot;
use ::builder_process::BuilderClientOptions;
use std::sync::Mutex;

/// The `ProjectBuilder` of a server process: sync's `BuilderClient` (which runs `<program> builder` as a child and
/// restarts it), started by the first `ensure`. A process that answers no tool call, such as a server candidate
/// that finds the lock held and exits, so runs no builder. `release` before that start has nothing to let go of
/// and does nothing; `stop` stops a started client, and after it nothing starts one.
pub struct BuilderOnDemand {
    pub(super) options: BuilderClientOptions,
    pub(super) slot: Mutex<BuilderSlot>,
}
