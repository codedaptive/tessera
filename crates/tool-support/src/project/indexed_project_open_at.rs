//! `IndexedProject::open_at`.

use std::path::PathBuf;
use std::sync::Mutex;

use ::graph::graph::store_reader::StoreGraph;
use ::search::search::corpus::SearchReader;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::search::search::scoring::derive_project_name_tokens;

use super::database_open_error::database_open_error;
use super::indexed_project::IndexedProject;
use super::stat_index::stat_index;

impl IndexedProject {
    /// Open, for reading, the plain index at `db_path` of the project at the canonical `root`: the database through
    /// `StoreGraph::open`, then its search sidecar beside `db_path` when it is current for that store
    /// (`SearchReader::open_current`), and the project's name tokens for the search (`derive_project_name_tokens`).
    /// The stat is taken first, so a write landing during the open makes the recorded stat older than what was read,
    /// never newer. Search reads its own sidecar and offers no layer ids; an overlay file is refused here (`StoreError::OverlayNeedsBase`).
    ///
    /// An error, in the form of the fork's `DatabaseOpenError` ("Could not open the Ting database at <path>:
    /// <reason>.", the store's reason in place of SQLite's message, without its result code and hint), when there is
    /// no index file, it is not a Tessera index of this format, or it cannot be read. A sidecar that is not current or
    /// cannot be read, or a content revision that cannot be read, is not an error here: the project opens without a
    /// sidecar and `search` tries again, reporting what it cannot read.
    pub(super) fn open_at(root: PathBuf, db_path: PathBuf) -> Result<IndexedProject, String> {
        let opened_stat = stat_index(&db_path);
        let graph =
            StoreGraph::open(&db_path).map_err(|err| database_open_error(&db_path, err))?;
        let search = SearchReader::open_current(&db_path, graph.store())
            .ok()
            .flatten();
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
