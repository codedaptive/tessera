//! `IndexedProject::open`.

use std::path::Path;
use std::sync::Mutex;

use crate::shared::git::canonical_path;
use crate::store::location::database_path;
use crate::tools::graph::store_reader::StoreGraph;
use crate::tools::search::corpus::SearchReader;
use crate::tools::search::rank::{NodeCatalog, SearchOptions};
use crate::tools::search::scoring::derive_project_name_tokens;

use super::indexed_project::IndexedProject;
use super::stat_index::stat_index;

impl IndexedProject {
    /// Open the index of the project at `root` for reading: the database at `database_path(root)` through
    /// `StoreGraph::open`, then its search sidecar (`SearchReader::open`), and the project's name tokens for the
    /// search (`derive_project_name_tokens`). The stat is taken first, so a write landing during the open makes the
    /// recorded stat older than what was read, never newer.
    ///
    /// An error, in the form of the fork's `DatabaseOpenError` ("Could not open the CodeGraph database at <path>:
    /// <reason>.", the store's reason in place of SQLite's message, without its result code and hint), when there is
    /// no index file, it is not a Tessera index of this format, or it cannot be read. A sidecar that cannot be read is
    /// not an error here: the project opens without one and `search` reports it.
    pub fn open(root: &Path) -> Result<IndexedProject, String> {
        let root = canonical_path(root);
        let db_path = database_path(&root);
        let opened_stat = stat_index(&db_path);
        let graph = StoreGraph::open(&db_path).map_err(|err| {
            format!(
                "Could not open the CodeGraph database at {}: {err}.",
                db_path.display()
            )
        })?;
        let search = SearchReader::open(&db_path).ok().flatten();
        let search_options = SearchOptions {
            project_name_tokens: Some(derive_project_name_tokens(&root)),
            ..SearchOptions::default()
        };
        Ok(IndexedProject {
            root,
            db_path,
            graph,
            search: Mutex::new(search),
            catalog: Mutex::new(NodeCatalog::default()),
            search_options,
            opened_stat,
        })
    }
}
