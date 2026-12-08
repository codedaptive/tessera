//! `IndexedProject::open`.

use std::path::Path;
use std::sync::Mutex;

use ::shared::git::canonical_path;
use ::store::location::database_path;
use ::graph::graph::store_reader::StoreGraph;
use ::search::search::corpus::SearchReader;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::search::search::scoring::derive_project_name_tokens;

use super::database_open_error::database_open_error;
use super::indexed_project::IndexedProject;
use super::stat_index::stat_index;

impl IndexedProject {
    /// Open the index of the project at `root` for reading: the database at `database_path(root)` through
    /// `StoreGraph::open`, then its search sidecar (`SearchReader::open`), and the project's name tokens for the
    /// search (`derive_project_name_tokens`). The stat is taken first, so a write landing during the open makes the
    /// recorded stat older than what was read, never newer. This is a plain index: search reads its own sidecar and
    /// offers no layer ids; an overlay file is refused here (`StoreError::OverlayNeedsBase`), and `open_overlay` opens
    /// one over its base stack.
    ///
    /// An error, in the form of the fork's `DatabaseOpenError` ("Could not open the CodeGraph database at <path>:
    /// <reason>.", the store's reason in place of SQLite's message, without its result code and hint), when there is
    /// no index file, it is not a Tessera index of this format, or it cannot be read. A sidecar that cannot be read is
    /// not an error here: the project opens without one and `search` reports it.
    pub fn open(root: &Path) -> Result<IndexedProject, String> {
        let root = canonical_path(root);
        let db_path = database_path(&root);
        let opened_stat = stat_index(&db_path);
        let graph =
            StoreGraph::open(&db_path).map_err(|err| database_open_error(&db_path, err))?;
        let search = SearchReader::open(&db_path).ok().flatten();
        let search_options = SearchOptions {
            project_name_tokens: Some(derive_project_name_tokens(&root)),
            ..SearchOptions::default()
        };
        Ok(IndexedProject {
            root,
            search_path: db_path.clone(),
            db_path,
            graph,
            base: None,
            layer_ids: Mutex::new(None),
            search: Mutex::new(search),
            catalog: Mutex::new(NodeCatalog::default()),
            search_options,
            opened_stat,
        })
    }
}
