//! `BuilderOnDemand` as the server's `ProjectBuilder`.

use super::builder_slot::BuilderSlot;
use super::project_ensure_outcome_from_sync::project_ensure_outcome_from_sync;
use super::{BuilderOnDemand, ProjectBuilder, ProjectEnsureOutcome};
use ::builder_process::BuilderClient;
use ::builder::BuilderFreshness;
use std::path::Path;
use std::sync::{Arc, MutexGuard};

impl ProjectBuilder for BuilderOnDemand {
    /// Starts the client on the first call (`BuilderClient::start` never fails and returns once the child is
    /// spawned, so it runs under the slot's lock and two first calls start one client), then asks it
    /// (`BuilderClient::ensure`) and translates its answer. After `stop`, answers `None`.
    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> ProjectEnsureOutcome {
        let client = {
            let mut slot = slot(self);
            match &*slot {
                BuilderSlot::Stopped => return ProjectEnsureOutcome::default(),
                BuilderSlot::Running(client) => client.clone(),
                BuilderSlot::Idle => {
                    let client = Arc::new(BuilderClient::start(self.options.clone()));
                    *slot = BuilderSlot::Running(client.clone());
                    client
                }
            }
        };
        let anchor_root = anchor_root.to_string_lossy();
        project_ensure_outcome_from_sync(client.ensure(&project_path.to_string_lossy(), Some(&anchor_root)))
    }

    /// Reads a running client's pushed state only: no client start and no builder round trip.
    fn freshness(&self, root: &Path) -> Option<BuilderFreshness> {
        let client = match &*slot(self) {
            BuilderSlot::Running(client) => client.clone(),
            BuilderSlot::Idle | BuilderSlot::Stopped => return None,
        };
        client.freshness(&root.to_string_lossy())
    }

    /// `BuilderClient::release` on a started client; a client not started (or stopped) holds nothing.
    fn release(&self, root: &Path) {
        let client = match &*slot(self) {
            BuilderSlot::Running(client) => client.clone(),
            BuilderSlot::Idle | BuilderSlot::Stopped => return,
        };
        client.release(&root.to_string_lossy());
    }

    /// Marks the slot stopped, then `BuilderClient::stop` on the client it held, if one was started.
    fn stop(&self) {
        let previous = std::mem::replace(&mut *slot(self), BuilderSlot::Stopped);
        if let BuilderSlot::Running(client) = previous {
            client.stop();
        }
    }
}

/// The builder's slot, through a poisoned lock too: the slot is replaced whole, so it is never left half-written.
fn slot(builder: &BuilderOnDemand) -> MutexGuard<'_, BuilderSlot> {
    builder.slot.lock().unwrap_or_else(|e| e.into_inner())
}
