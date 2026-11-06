//! `Connection`: one PersistenceKit SQLite connection, as the store holds it.

use std::sync::Arc;

use persistence_kit::{RowStore, SqliteStorage};

/// The Kit's storage and its row interface. Both share the one SQLite connection, which closes when both are
/// dropped.
pub(in crate::store::database) struct Connection {
    /// The Kit's storage; it owns the connection.
    pub(in crate::store::database) storage: SqliteStorage,
    /// The Kit's row interface on that connection.
    pub(in crate::store::database) rows: Arc<dyn RowStore>,
}
