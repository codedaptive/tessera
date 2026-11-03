//! The data directory names a project's index lives under (the fork's `src/directory.ts`).

/// The default data directory WSL gives a fresh project on a Windows drive to keep its index separate from
/// Windows' default `.codegraph` directory (issue #995); an explicit `CODEGRAPH_DIR` overrides this selection.
pub(in crate::store) const WSL_CODEGRAPH_DIR: &str = ".codegraph-wsl";
