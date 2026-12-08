//! `open_layer_base`: open the base of a layer read-only, whether that base is an index or itself a layer.
//!
//! Proven by the tests `zit_writer_open_finishes_a_stopped_overlay_build`,
//! `zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current` and
//! `zit_reader_with_no_builder_reports_not_current` (crates/tessera/tests/sync/overlay_wire.rs), and
//! `zit_request_layer_over_a_zone_layer_holds_only_the_request_changes` (crates/tessera/tests/sync/overlay_stack.rs),
//! which walks the stacked path.

use std::path::Path;

use crate::registry::{project_layer_of, ProjectKind};
use ::store::location::database_path;
use ::store::{LayeredStore, OverlayBase, Store, StoreError};

/// How many layers deep a base stack is opened before the open is refused. Registration refuses a loop; this bounds
/// the recursion should a loop's records exist anyway.
const MAX_LAYER_DEPTH: usize = 8;

/// The index at `base_root` opened for reading: `Store::open_reader` of its `database_path`, or, when `base_root`
/// itself has an overlay layer record (`project_layer_of`, kind `Overlay`), `LayeredStore::open_reader` of its
/// overlay over its own base, opened the same way. A stack deeper than eight layers is `StoreError::Unreadable`.
/// Store errors (no index at a root, a file of the wrong kind) are returned as the open gives them.
pub fn open_layer_base(state_dir: &Path, base_root: &Path) -> Result<Box<dyn OverlayBase>, StoreError> {
    open_at_depth(state_dir, base_root, 0)
}

/// `open_layer_base` of `base_root`, `depth` layers below the first base asked for.
fn open_at_depth(state_dir: &Path, base_root: &Path, depth: usize) -> Result<Box<dyn OverlayBase>, StoreError> {
    let path = database_path(base_root);
    let Some(layer) = project_layer_of(state_dir, base_root).filter(|layer| layer.kind == ProjectKind::Overlay) else {
        return Ok(Box::new(Store::open_reader(&path)?));
    };
    if depth >= MAX_LAYER_DEPTH {
        let reason = format!("its layers stack more than {MAX_LAYER_DEPTH} deep");
        return Err(StoreError::Unreadable { path, reason });
    }
    let below = open_at_depth(state_dir, Path::new(&layer.base), depth + 1)?;
    Ok(Box::new(LayeredStore::open_reader(&path, below)?))
}
