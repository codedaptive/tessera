//! `RustCrate`: one of the project's crates, as its manifest describes it.

use std::collections::{BTreeMap, BTreeSet};

/// A project crate (the fork's `RustCrate`).
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct RustCrate {
    /// Its package name as code writes it (`tokio_test`).
    pub name: String,
    /// Each dependency of any kind that is a project crate: the name code writes → that crate's directory.
    pub keys: BTreeMap<String, String>,
    /// The project crates its `[dependencies]` name, by directory: the ones it can re-export from.
    pub deps: BTreeSet<String>,
    /// The library root its manifest gives a `path` of its own (`[lib] path = …`), as a project file.
    pub lib: Option<String>,
    /// The binaries' roots its manifest gives a `path` (ripgrep's `crates/core/main.rs`), as project files.
    pub bins: Vec<String>,
    /// The example, test and bench roots the manifest places with a `path`, as project files (fork 4fdda779).
    pub others: Vec<String>,
}
