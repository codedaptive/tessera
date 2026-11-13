//! `GoImport`: one name a Go file's imports bind.

/// A name a Go file binds through its imports and the import path it names (fork
/// `src/resolution/import-resolver.ts:2357-2358`, the `ImportMapping`s of `extractGoImports`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GoImport {
    /// The name the file writes: the alias, else the path's last element, or the package name goimports assumes.
    pub(crate) local_name: String,
    /// The import path.
    pub(crate) source: String,
}
