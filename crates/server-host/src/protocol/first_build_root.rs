//! The root whose first build is in progress for a CLI control request, asked before the server picks an index.

use ::host_lock::writer::{rebuild_in_progress_in, RebuildInProgress};
use ::store::location::is_initialized_in;
use std::path::{Path, PathBuf};

/// The root whose first build is in progress (spec rule 39), so that no finished index exists there yet, in the
/// request's raw data folder `folder`: `rebuild_in_progress_in` answers `FirstBuild`, the same rule the CLI's
/// rebuild warning stays silent on. When `start_is_root`, `start` alone. Otherwise the nearest of `start` and its
/// ancestors with a first build, where the walk stops at the first directory with an initialized index that is not
/// a first build (`is_initialized_in`): that is the index the command answers from, so it gives None. None when
/// there is no first build.
pub(super) fn first_build_root(start: &Path, start_is_root: bool, folder: Option<&str>) -> Option<PathBuf> {
    let first_build = |dir: &Path| rebuild_in_progress_in(dir, folder) == Some(RebuildInProgress::FirstBuild);
    if start_is_root {
        return first_build(start).then(|| start.to_path_buf());
    }
    for dir in start.ancestors() {
        if first_build(dir) {
            return Some(dir.to_path_buf());
        }
        if is_initialized_in(dir, folder) {
            return None;
        }
    }
    None
}
