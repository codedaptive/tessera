//! `BuilderClient::layer_ready`: a reader's ask that a layer root be current before it answers from it.
//!
//! Proven by the tests `zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current` and
//! `zit_reader_with_no_builder_reports_not_current` (crates/tessera/tests/sync/overlay_wire.rs).

use std::path::Path;

use super::{BuilderClient, LayerReadiness};
use ::builder::read_layer_currency;
use ::host_lock::lockfile::is_process_alive;
use ::host_lock::writer::{read_writer_lock, WRITER_LOCK_FILE};
use ::index::overlay::OverlayCurrency;

impl BuilderClient {
    /// Whether `root`'s layer can answer, without writing anything here (the reader never writes; a layer that is not
    /// current never answers). Not a layer (`read_layer_currency` answers `None`): `NotALayer`. A current overlay:
    /// `Current`. A marked or stale one with no live process holding `root`'s `writer.pid`: `NotCurrent`, without
    /// asking. Else the builder is asked to sync `root` (`sync`, which runs a layer root's catch-up) and the currency
    /// read again: `Current` if it now is, `NotCurrent` otherwise, and when the sync fails (with its message). A
    /// currency that cannot be read is `NotCurrent` with the store's message.
    pub fn layer_ready(&self, state_dir: &Path, root: &Path) -> LayerReadiness {
        match read_layer_currency(state_dir, root) {
            Ok(None) => return LayerReadiness::NotALayer,
            Ok(Some(OverlayCurrency::Current)) => return LayerReadiness::Current,
            Ok(Some(OverlayCurrency::Marked | OverlayCurrency::Stale)) => {}
            Err(error) => return LayerReadiness::NotCurrent(error.to_string()),
        }
        let writer = read_writer_lock(root, WRITER_LOCK_FILE).filter(|holder| is_process_alive(holder.pid));
        if writer.is_none() {
            return LayerReadiness::NotCurrent(format!("no index builder holds {}", root.display()));
        }
        if let Err(error) = self.sync(&root.to_string_lossy()) {
            return LayerReadiness::NotCurrent(error.message().to_string());
        }
        match read_layer_currency(state_dir, root) {
            Ok(Some(OverlayCurrency::Current)) => LayerReadiness::Current,
            Ok(_) => LayerReadiness::NotCurrent(format!("the overlay of {} is not current after its sync", root.display())),
            Err(error) => LayerReadiness::NotCurrent(error.to_string()),
        }
    }
}
