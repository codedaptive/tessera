//! `IndexedProject::open_overlay`.

use std::path::Path;
use std::sync::Mutex;

use ::graph::graph::store_reader::StoreGraph;
use ::search::search::corpus::SearchReader;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::search::search::scoring::derive_project_name_tokens;
use ::shared::git::canonical_path;
use ::store::location::database_path;
use ::store::LayeredStore;
use ::store::Store;

use super::database_open_error::database_open_error;
use super::indexed_project::IndexedProject;
use super::stat_index::stat_index;

impl IndexedProject {
    /// Open, for reading, the overlay at `overlay_root` over the index at `base_root`: the overlay database
    /// (`database_path(overlay_root)`) through `LayeredStore::open_reader` over a reader on the base's database, as
    /// the graph's store, whose reads answer the merged view (except the unlinked-references full-name read,
    /// `Store::failed_references_with_full_name`, which answers the overlay file alone; status answers on an overlay
    /// with merged counts, the base's sidecar flag, the overlay file's size and no pending-changes figure); a second
    /// reader on the base, for `layer_ids`; and the base's search sidecar, since the overlay has none of its own
    /// (search offers the overlay's own node ids beside its hits). The search settings take the overlay root's name
    /// tokens. The overlay's stat is taken first, as `open` takes it.
    ///
    /// An error in `open`'s form ("Could not open the CodeGraph database at <path>: <reason>.", with the path of the
    /// database refused) when the base or the overlay has no index file (`StoreError::NoIndex`), the base is itself an
    /// overlay (`StoreError::OverlayNeedsBase`), the overlay file is not an overlay (`StoreError::NotAnOverlay`), or
    /// either is not of this format (`StoreError::SchemaVersion`).
    /// Whether the overlay's pin still matches the base is not checked here: each read checks it and fails with
    /// `StoreError::StaleLayer`'s text, which asks to rebuild the overlay.
    pub fn open_overlay(overlay_root: &Path, base_root: &Path) -> Result<IndexedProject, String> {
        let root = canonical_path(overlay_root);
        let db_path = database_path(&root);
        let search_path = database_path(&canonical_path(base_root));
        let opened_stat = stat_index(&db_path);
        let base = Store::open_reader(&search_path)
            .map_err(|err| database_open_error(&search_path, err))?;
        let layered = LayeredStore::open_reader(&db_path, Box::new(base))
            .map_err(|err| database_open_error(&db_path, err))?;
        let graph = StoreGraph::from_store(layered.into_store());
        let base = Store::open_reader(&search_path)
            .map_err(|err| database_open_error(&search_path, err))?;
        let search = SearchReader::open(&search_path).ok().flatten();
        let search_options = SearchOptions {
            project_name_tokens: Some(derive_project_name_tokens(&root)),
            ..SearchOptions::default()
        };
        Ok(IndexedProject {
            root,
            db_path,
            search_path,
            graph,
            base: Some(base),
            layer_ids: Mutex::new(None),
            search: Mutex::new(search),
            catalog: Mutex::new(NodeCatalog::default()),
            search_options,
            opened_stat,
        })
    }
}
