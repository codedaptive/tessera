//! `SchemaProbeResult`: the store version read through the Kit, which may switch a SQLite file to WAL.

/// No store version read (including a failed read) or SQLite's NOTADB counts as uninitialized; never deletes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SchemaProbeResult {
    Schema,
    NoSchema,
    NotSqlite,
    /// Busy, locked, inaccessible, corrupt, or otherwise impossible to inspect conservatively.
    Unknown,
}
