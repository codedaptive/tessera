//! `layer_catch_up`: the builder's catch-up of a layer root, through `catch_up_overlay`.
//!
//! Proven by the tests `zit_writer_open_finishes_a_stopped_overlay_build` and
//! `zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current` (crates/tessera/tests/sync/overlay_wire.rs).

use std::path::Path;

use super::open_layer_base::open_layer_base;
use super::service_shared::ServiceShared;
use crate::registry::ProjectLayer;
use ::index::overlay::{catch_up_overlay, OverlayError};
use ::index::{IndexOptions, SyncResult};
use ::repo_state::GitVcs;
use ::store::location::database_path;
use ::store::Store;
use ::watch_sync::{classify_store_error, WatchSyncError};

/// Opens `layer`'s base read-only (`open_layer_base`) and brings the overlay at `database_path(root)` up to date with
/// the working copy at `root` (`catch_up_overlay`, git as the change source, default index options): built when missing
/// or stale, finished when marked, rebuilt when current and `refresh` is set, or when its recorded scope digest
/// (`LAYER_SCOPE_DIGEST_KEY`) is absent, empty or not the folder's now. Returns the overlay's write handle and the sync
/// it ran, if any. Store errors go through `classify_store_error`; a base being written (`OverlayError::BaseMoving`)
/// and a version-control failure are `WatchSyncError::Failed` naming `root`.
pub(super) fn layer_catch_up(
    shared: &ServiceShared,
    root: &Path,
    layer: &ProjectLayer,
    refresh: bool,
) -> Result<(Store, Option<SyncResult>), WatchSyncError> {
    let base = open_layer_base(&shared.options.state_dir, Path::new(&layer.base)).map_err(|e| classify_store_error(&e))?;
    let options = IndexOptions::default();
    catch_up_overlay(&database_path(root), base, &GitVcs::default(), root, refresh, &options, &mut |_| {}, None)
        .map_err(|error| {
            let root = root.display();
            match error {
                OverlayError::Store(e) => classify_store_error(&e),
                OverlayError::BaseMoving => {
                    WatchSyncError::Failed(format!("the base of {root} is being written; its overlay is not current yet"))
                }
                OverlayError::NoRevision => {
                    WatchSyncError::Failed(format!("the base of {root} records no revision to build its overlay against"))
                }
                OverlayError::Vcs(e) => WatchSyncError::Failed(format!("could not read the changes of {root}: {e}")),
            }
        })
}
