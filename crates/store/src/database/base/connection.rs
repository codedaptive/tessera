//! `Connection`: one PersistenceKit SQLite connection, as the store holds it.

use std::sync::Arc;

use persistence_kit::{RowStore, SqliteStorage};

/// The Kit's storage and its row interface. Both share the one SQLite connection, which closes when the store's
/// `Connection` and every handle cloned from it (`Store::storage`, `Store::rows`) are dropped.
pub(in crate::database) struct Connection {
    /// The Kit's storage; it owns the connection and runs its transactions.
    pub(in crate::database) storage: Arc<SqliteStorage>,
    /// The Kit's row interface on that connection.
    pub(in crate::database) rows: Arc<dyn RowStore>,
}
