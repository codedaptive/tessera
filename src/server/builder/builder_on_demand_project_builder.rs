//! `BuilderOnDemand` as the server's `ProjectBuilder`.

use super::builder_slot::BuilderSlot;
use super::{BuilderOnDemand, ProjectBuilder};
use crate::sync::BuilderClient;
use std::path::Path;
use std::sync::{Arc, MutexGuard};

impl ProjectBuilder for BuilderOnDemand {
    /// Starts the client on the first call (`BuilderClient::start` never fails and returns once the child is
    /// spawned, so it runs under the slot's lock and two first calls start one client), then asks it
    /// (`BuilderClient::ensure`). Its answer (`ready`, `building` or `none`) is not used: the tool finds the
    /// index itself and answers from whatever exists. After `stop`, nothing.
    fn ensure(&self, project_path: &Path, anchor_root: &Path) {
        let client = {
            let mut slot = slot(self);
            match &*slot {
                BuilderSlot::Stopped => return,
                BuilderSlot::Running(client) => client.clone(),
                BuilderSlot::Idle => {
                    let client = Arc::new(BuilderClient::start(self.options.clone()));
                    *slot = BuilderSlot::Running(client.clone());
                    client
                }
            }
        };
        let anchor_root = anchor_root.to_string_lossy();
        client.ensure(&project_path.to_string_lossy(), Some(&anchor_root));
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
