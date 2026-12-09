//! `BuilderClient::layer_ready_in`: a reader's ask that a layer root's index in a folder be current before it answers
//! from it.
//!
//! Proven by the tests `zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current` and
//! `zit_reader_with_no_builder_reports_not_current` (crates/tessera/tests/sync/overlay_wire.rs), and in a named folder
//! by `zit_layer_uses_the_same_folder_for_its_base` (crates/tessera/tests/sync/builder_hold_folder.rs).

use std::path::Path;

use super::{BuilderClient, LayerReadiness};
use ::builder::{read_layer_currency_in, read_writer_lock_in};
use ::host_lock::lockfile::is_process_alive;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::index::overlay::OverlayCurrency;

impl BuilderClient {
    /// Whether `root`'s layer in the index folder `folder` (None: the default folder; its base read in the same folder,
    /// SPEC rule 39) can answer, without writing anything here (the reader never writes; a layer that is not current
    /// never answers). Not a layer (`read_layer_currency_in` answers `None`): `NotALayer`. A current overlay:
    /// `Current`. A marked or stale one with no live process holding `root`'s `writer.pid` in that folder:
    /// `NotCurrent`, without asking. Else the builder is asked to sync `root` in that folder (`sync_result_in`, which
    /// runs a layer root's catch-up) and the currency read again: `Current` if it now is, `NotCurrent` otherwise, and
    /// when the sync fails (with its message; a reply that carries no result object is a failure). A currency that
    /// cannot be read (a base with no index in that folder among them) is `NotCurrent` with the store's message.
    pub fn layer_ready_in(&self, state_dir: &Path, root: &Path, folder: Option<&str>) -> LayerReadiness {
        match read_layer_currency_in(state_dir, root, folder) {
            Ok(None) => return LayerReadiness::NotALayer,
            Ok(Some(OverlayCurrency::Current)) => return LayerReadiness::Current,
            Ok(Some(OverlayCurrency::Marked | OverlayCurrency::Stale)) => {}
            Err(error) => return LayerReadiness::NotCurrent(error.to_string()),
        }
        let writer = read_writer_lock_in(root, folder, WRITER_LOCK_FILE).filter(|holder| is_process_alive(holder.pid));
        if writer.is_none() {
            return LayerReadiness::NotCurrent(format!("no index builder holds {}", root.display()));
        }
        if let Err(error) = self.sync_result_in(&root.to_string_lossy(), folder) {
            return LayerReadiness::NotCurrent(error.message().to_string());
        }
        match read_layer_currency_in(state_dir, root, folder) {
            Ok(Some(OverlayCurrency::Current)) => LayerReadiness::Current,
            Ok(_) => LayerReadiness::NotCurrent(format!("the overlay of {} is not current after its sync", root.display())),
            Err(error) => LayerReadiness::NotCurrent(error.to_string()),
        }
    }
}
