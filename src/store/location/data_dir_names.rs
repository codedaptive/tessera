//! The data directory names a project's index lives under (the fork's `src/directory.ts`).

/// The default per-project data directory name.
pub(in crate::store) const DEFAULT_CODEGRAPH_DIR: &str = ".codegraph";

/// The data directory WSL gives a fresh project on a Windows drive, so that it never shares one index with
/// CodeGraph on Windows (issue #995).
pub(in crate::store) const WSL_CODEGRAPH_DIR: &str = ".codegraph-wsl";
