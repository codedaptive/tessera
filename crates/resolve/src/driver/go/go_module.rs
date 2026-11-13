//! `GoModule`: a Go module of the project.

/// A `go.mod` of the project (fork `src/resolution/go-module.ts:20-25`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GoModule {
    /// The path its `module` directive declares, e.g. `github.com/go-chi/chi/v5`.
    pub(crate) module_path: String,
    /// The project-relative directory holding the `go.mod`, `""` for the project root.
    pub(crate) root_dir: String,
}
