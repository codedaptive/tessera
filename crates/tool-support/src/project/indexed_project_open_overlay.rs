//! `IndexedProject::open_overlay`.

use std::path::{Path, PathBuf};

use ::store::location::database_path;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// Open, for reading, the overlay at `overlay_root` over its base stack `bases`, top first: `bases[0]` is the
    /// overlay's own base and the last entry is a full index. The bottom index opens with `Store::open_reader`, each
    /// base above it with `LayeredStore::open_reader` over the one below, and the overlay database
    /// (`database_path(overlay_root)`) with `LayeredStore::open_reader` over the top base, as the graph's store. Every
    /// layer's database is at `database_path` of its root (`open_overlay_in` takes a named data folder instead). Its
    /// reads answer the merged view (except the unlinked-references full-name read,
    /// `Store::failed_references_with_full_name`, which answers the overlay file alone; status answers on an overlay
    /// with merged counts, the bottom index's sidecar flag, the overlay file's size and no pending-changes figure).
    /// A second reader on the bottom index serves `layer_ids`, and search reads the bottom index's sidecar, since no
    /// layer has one of its own (search offers the ids of the nodes the layers hold over the bottom index beside its
    /// hits). The search settings take the overlay root's name tokens. The overlay's stat is taken first, as `open`
    /// takes it. An empty `bases` opens `overlay_root` as a plain index (`open`).
    ///
    /// An error in `open`'s form ("Could not open the CodeGraph database at <path>: <reason>.", with the path of the
    /// database refused) when a layer has no index file (`StoreError::NoIndex`), the bottom entry is itself an
    /// overlay (`StoreError::OverlayNeedsBase`), the overlay or an upper base is not an overlay
    /// (`StoreError::NotAnOverlay`), or a layer is not of this format (`StoreError::SchemaVersion`).
    /// Whether each layer's pin still matches the layer below is not checked here: each read through the graph checks
    /// it and fails with `StoreError::StaleLayer`, and a tool's one-state answer then gives the catch-up guidance in
    /// place of entries (`stale_layer_states`, `stale_layer_answer`).
    pub fn open_overlay(overlay_root: &Path, bases: &[PathBuf]) -> Result<IndexedProject, String> {
        IndexedProject::open_overlay_at(overlay_root, bases, &database_path)
    }
}
