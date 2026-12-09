//! `BuilderOnDemand` as the server's `ProjectBuilder`.

use super::builder_slot::BuilderSlot;
use super::project_ensure_outcome_from_sync::project_ensure_outcome_from_sync;
use super::{BuilderOnDemand, ProjectBuilder, ProjectEnsureOutcome};
use ::builder_process::BuilderClient;
use ::builder::registry::{ProjectKind, RegisteredProject};
use ::builder::{BuildAnswer, BuildProgress, BuilderFreshness, CatchUpOutcome, InitAnswer, PathsSync, SeedOutcome, SyncAnswer};
use std::path::Path;
use std::sync::{Arc, MutexGuard};
use std::time::Duration;

impl ProjectBuilder for BuilderOnDemand {
    /// Starts the client on the first call (`BuilderClient::start` never fails and returns once the child is
    /// spawned, so it runs under the slot's lock and two first calls start one client), then asks it
    /// (`BuilderClient::ensure`) and translates its answer. After `stop`, answers `None`.
    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> ProjectEnsureOutcome {
        let Some(client) = client(self) else {
            return ProjectEnsureOutcome::default();
        };
        let anchor_root = anchor_root.to_string_lossy();
        project_ensure_outcome_from_sync(client.ensure(&project_path.to_string_lossy(), Some(&anchor_root)))
    }

    /// Starts the client if needed, then asks for the builder's lowest-priority window.
    fn run_maintenance(&self) -> Option<Result<::builder::MaintenanceReport, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.run_maintenance())
    }

    /// Starts the client if needed, then asks the builder to sync `root` now and waits for its whole result
    /// (`BuilderClient::sync_result`). A root another writer process owns answers `Ok(None)`: that process syncs
    /// it. After `stop`, answers `None`.
    fn sync(&self, root: &Path) -> Option<Result<Option<SyncAnswer>, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.sync_result(&root.to_string_lossy()))
    }

    /// Starts the client if needed, then asks the builder to sync the named `paths` of `root` now and waits for its
    /// answer, with no timeout (`BuilderClient::sync_paths`, as `sync`). After `stop`, answers `None`.
    fn sync_paths(&self, root: &Path, paths: &[String]) -> Option<Result<PathsSync, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.sync_paths(&root.to_string_lossy(), paths))
    }

    /// Starts the client if needed, then asks the builder to seed the worktree `project_path` names and waits for
    /// its outcome, with no timeout (`BuilderClient::seed_worktree` never fails). After `stop`, answers `None`.
    fn seed(&self, project_path: &Path) -> Option<SeedOutcome> {
        Some(client(self)?.seed_worktree(&project_path.to_string_lossy()))
    }

    /// Starts the client if needed, then asks the builder to register `root` over `base` as a `kind` layer and waits
    /// for the record or its refusal, with no timeout (`BuilderClient::register`, which checks the base). After
    /// `stop`, answers `None`.
    fn register(
        &self,
        root: &Path,
        base: &str,
        kind: ProjectKind,
    ) -> Option<Result<RegisteredProject, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.register(&root.to_string_lossy(), base, kind))
    }

    /// Starts the client if needed, then asks the builder to build `root`'s new index in `folder` and waits for its
    /// answer, with no timeout (`BuilderClient::init_in`). After `stop`, answers `None`.
    fn init(&self, root: &Path, folder: Option<&str>) -> Option<Result<InitAnswer, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.init_in(&root.to_string_lossy(), folder))
    }

    /// Starts the client if needed, then asks the builder to rebuild `root`'s index in `folder` and waits for its
    /// answer, with no timeout (`BuilderClient::index_in`). After `stop`, answers `None`.
    fn index(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
    ) -> Option<Result<BuildAnswer, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.index_in(&root.to_string_lossy(), folder, quiet))
    }

    /// `init`, through `BuilderClient::init_in_with_progress`: each of the build's progress reports reaches `progress`
    /// as a `BuildProgress`, in order, before the answer. After `stop`, answers `None` and reports nothing.
    fn init_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        progress: &mut dyn FnMut(&BuildProgress),
    ) -> Option<Result<InitAnswer, ::watch_sync::WatchSyncError>> {
        let root = root.to_string_lossy();
        Some(client(self)?.init_in_with_progress(&root, folder, &mut |p| progress(&BuildProgress::from(p))))
    }

    /// `index`, through `BuilderClient::index_in_with_progress`: each of the rebuild's progress reports reaches
    /// `progress` as a `BuildProgress`, in order, before the answer. After `stop`, answers `None` and reports nothing.
    fn index_with_progress(
        &self,
        root: &Path,
        folder: Option<&str>,
        quiet: bool,
        progress: &mut dyn FnMut(&BuildProgress),
    ) -> Option<Result<BuildAnswer, ::watch_sync::WatchSyncError>> {
        let root = root.to_string_lossy();
        Some(client(self)?.index_in_with_progress(&root, folder, quiet, &mut |p| progress(&BuildProgress::from(p))))
    }

    /// Starts the client if needed, then asks the builder to let go of `root` in `folder` and delete that index, and
    /// waits for its answer, with no timeout (`BuilderClient::remove_index_in`). After `stop`, answers `None`.
    fn remove_index(&self, root: &Path, folder: Option<&str>) -> Option<Result<bool, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.remove_index_in(&root.to_string_lossy(), folder))
    }

    /// Starts the client if needed, then asks the builder to catch the held layer `root` up and waits for its
    /// outcome up to `timeout` (`BuilderClient::catch_up_layer`). After `stop`, answers `None`.
    fn catch_up_layer(
        &self,
        root: &Path,
        timeout: Duration,
    ) -> Option<Result<CatchUpOutcome, ::watch_sync::WatchSyncError>> {
        Some(client(self)?.catch_up_layer(&root.to_string_lossy(), timeout))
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

/// Both first-use paths start under the slot lock so concurrent calls share one client.
fn client(builder: &BuilderOnDemand) -> Option<Arc<BuilderClient>> {
    let mut slot = slot(builder);
    match &*slot {
        BuilderSlot::Stopped => None,
        BuilderSlot::Running(client) => Some(client.clone()),
        BuilderSlot::Idle => {
            let client = Arc::new(BuilderClient::start(builder.options.clone()));
            *slot = BuilderSlot::Running(client.clone());
            Some(client)
        }
    }
}

/// The builder's slot, through a poisoned lock too: the slot is replaced whole, so it is never left half-written.
fn slot(builder: &BuilderOnDemand) -> MutexGuard<'_, BuilderSlot> {
    builder.slot.lock().unwrap_or_else(|e| e.into_inner())
}
