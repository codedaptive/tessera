//! `MigrationStep`: one thing a migration does.

use super::tail_rewrite::TailRewrite;

/// One step of a migration. Each SQL text is byte-identical to the string the fork passes to `db.exec` or
/// `db.prepare`, so the definitions SQLite stores in `sqlite_master` match a database the fork migrated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationStep {
    /// Run this SQL as one batch (it may hold several statements).
    Sql(&'static str),
    /// Run `sql` (an `ALTER TABLE ... ADD COLUMN`) only when `PRAGMA table_info(<table>)` lists no column named
    /// `column`. `ALTER TABLE` has no `IF NOT EXISTS`, and a database created from the current schema text already
    /// has the column when its migrations are replayed from an older recorded version.
    AddColumnIfMissing {
        /// The table the column belongs to.
        table: &'static str,
        /// The column's name.
        column: &'static str,
        /// The `ALTER TABLE` statement that adds it.
        sql: &'static str,
    },
    /// Rewrite `unresolved_refs.name_tail` on the rows a query selects (see `TailRewrite`).
    RewriteTails(TailRewrite),
}
