//! `SubprojectScanOptions`: the bounds of the sub-project down-scan (the fork's `opts` of
//! `findIndexedSubprojectRoots` in `src/directory.ts`).

/// How deep `find_indexed_subproject_roots` scans and how many roots it collects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubprojectScanOptions {
    /// The deepest level below the root whose directories are checked; the root's children are level 1.
    pub max_depth: usize,
    /// The scan stops once this many indexed roots are found.
    pub max: usize,
}
