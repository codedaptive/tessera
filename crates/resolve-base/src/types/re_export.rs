//! `ReExport`: a file's re-export (JS/TS `export ... from`, Python `from X import`), followed through barrels.

/// A re-export declared by a file.
#[derive(Debug, Clone, PartialEq)]
pub enum ReExport {
    /// `export { original as exported } from 'source'`.
    Named {
        exported_name: String,
        original_name: String,
        source: String,
    },
    /// `export * from 'source'`.
    Wildcard { source: String },
    /// `export * as exported from 'source'`: only `exported` is exported, the module's members through it.
    Namespace {
        exported_name: String,
        source: String,
    },
}
