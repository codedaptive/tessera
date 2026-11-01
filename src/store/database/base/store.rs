//! `Store`: an open index database.

use std::path::PathBuf;
use std::sync::Mutex;

use crate::store::database::base::connection::Connection;

/// Tessera's index database at one path, open on one PersistenceKit SQLite connection. A writer
/// (`Store::open_writer`, the builder) creates or migrates the file and may write; a reader (`Store::open_reader`,
/// the server) only reads: it writes no rows, schema or version, and refuses a file its connection setup would
/// change (design note, section 6). Calls on one `Store` run one at a time on its connection; a server that wants
/// reads side by side opens several readers.
pub struct Store {
    /// The connection, behind a lock so a writer can replace it after a failed `COMMIT` (`Store::reconnect`).
    pub(in crate::store::database) connection: Mutex<Connection>,
    /// The database file.
    pub(in crate::store::database) path: PathBuf,
    /// Whether this store was opened as the writer.
    pub(in crate::store::database) writable: bool,
    /// SQLite's busy timeout on the connection, in seconds, which `Store::reconnect` gives the new one.
    pub(in crate::store::database) busy_timeout_secs: f64,
}
