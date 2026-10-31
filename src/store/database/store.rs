//! `Store`: an open index database.

use std::path::PathBuf;
use std::sync::Arc;

use persistence_kit::{RowStore, SqliteStorage};

/// Tessera's index database at one path, open on one PersistenceKit SQLite connection. A writer
/// (`Store::open_writer`, the builder) creates or migrates the file and may write; a reader (`Store::open_reader`,
/// the server) only reads: it writes no rows, schema or version, and refuses a file its connection setup would
/// change (design note, section 6). Calls on one `Store` run one at a time on its connection; a server that wants
/// reads side by side opens several readers.
pub struct Store {
    /// The Kit's storage; it owns the connection.
    pub(super) storage: SqliteStorage,
    /// The Kit's row interface on that connection.
    pub(super) rows: Arc<dyn RowStore>,
    /// The database file.
    pub(super) path: PathBuf,
    /// Whether this store was opened as the writer.
    pub(super) writable: bool,
}
