//! `StoreProbes`: `FrontloadProbes` answered by the store's index-location functions.

use std::path::{Path, PathBuf};

use store::location::{find_indexed_subproject_roots, is_initialized, looks_like_project_root, SubprojectScanOptions};

use super::frontload_probes::FrontloadProbes;

/// The down-scan bounds the fork's hook uses (`findIndexedSubprojectRoots` defaults: depth 4, at most 64 roots).
const SCAN: SubprojectScanOptions = SubprojectScanOptions { max_depth: 4, max: 64 };

/// The real probes. `home` is the user's home directory, which the store's index gate refuses to scan (with its
/// parent); `None` leaves only the filesystem-root refusal.
pub(crate) struct StoreProbes {
    pub home: Option<PathBuf>,
}

impl FrontloadProbes for StoreProbes {
    fn is_initialized(&self, dir: &Path) -> bool {
        is_initialized(dir)
    }

    fn looks_like_project_root(&self, dir: &Path) -> bool {
        looks_like_project_root(dir)
    }

    fn find_indexed_subproject_roots(&self, root: &Path) -> Vec<PathBuf> {
        find_indexed_subproject_roots(root, self.home.as_deref(), SCAN)
    }
}
