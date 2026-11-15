//! `SubprojectScanOptions::default`: the fork's bounds, depth 4 and at most 64 roots (`findIndexedSubprojectRoots`
//! in `src/directory.ts`).

use super::SubprojectScanOptions;

impl Default for SubprojectScanOptions {
    fn default() -> Self {
        Self { max_depth: 4, max: 64 }
    }
}
