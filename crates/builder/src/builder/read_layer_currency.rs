//! `read_layer_currency`: whether a layer root's overlay in the default index folder is current, read without
//! writing.
//!
//! Proven by the tests `zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current` and
//! `zit_reader_with_no_builder_reports_not_current`, and over an incomplete or unrecorded base by
//! `zit_unsettled_read_layer_currency_uses_the_layer_completion` (crates/tessera/tests/sync/overlay_wire.rs).

use std::path::Path;

use super::read_layer_currency_in::read_layer_currency_in;
use ::index::overlay::OverlayCurrency;
use ::store::StoreError;

/// `read_layer_currency_in` of `root` in the default index folder.
pub fn read_layer_currency(state_dir: &Path, root: &Path) -> Result<Option<OverlayCurrency>, StoreError> {
    read_layer_currency_in(state_dir, root, None)
}
