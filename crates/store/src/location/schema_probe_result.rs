//! `SchemaProbeResult`: what a read-only SQLite schema inspection can prove.

/// Only an absent schema or SQLite's NOTADB proves that a nontrivial database is uninitialized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SchemaProbeResult {
    Schema,
    NoSchema,
    NotSqlite,
    /// Busy, locked, inaccessible, corrupt, or otherwise impossible to inspect conservatively.
    Unknown,
}
