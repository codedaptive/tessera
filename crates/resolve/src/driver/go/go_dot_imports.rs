//! `GoDotImports`: the packages a Go file dot-imports.

use std::cell::OnceCell;
use std::collections::HashSet;

/// What a Go file's dot imports (`import . "example.com/app/storage"`) give it (fork
/// `src/resolution/name-matcher.ts:26742-26770`, `GoDotImports`).
#[derive(Debug, Default)]
pub(crate) struct GoDotImports {
    /// The project directories of the dot-imported packages, in import order.
    pub(crate) dirs: Vec<String>,
    /// Whether the file dot-imports a package from outside the project.
    pub(crate) outside: bool,
    /// The type names the file's text declares, read on first need (`bare_type_dir`).
    pub(crate) types: OnceCell<HashSet<String>>,
}
