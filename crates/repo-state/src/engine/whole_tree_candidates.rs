//! `whole_tree_candidates`: every path a whole-tree reconcile classifies.

use std::collections::BTreeMap;
use std::path::Path;

use super::sync_candidate::SyncCandidate;
use ::source_files::scan_directory;
use ::source_files::ScanConfig;

/// The fork's full-scan candidates (`sync`, and the fallback of `getChangedFiles`): every file discovery lists under
/// `root` with `scan` (in scope), and every file of `tracked` (`(path, content_hash)` from the store) discovery no
/// longer lists (out of scope), sorted by path, each once. The second value is how many files discovery listed (the
/// fork's `filesChecked`).
pub(super) fn whole_tree_candidates(
    root: &Path,
    tracked: Vec<(String, String)>,
    scan: &ScanConfig,
) -> (Vec<SyncCandidate>, usize) {
    let mut tracked: BTreeMap<String, String> = tracked.into_iter().collect();
    let paths = scan_directory(root, scan);
    let files_checked = paths.len();
    let mut candidates: Vec<SyncCandidate> = paths
        .into_iter()
        .map(|path| {
            let tracked_hash = tracked.remove(&path);
            SyncCandidate { path, tracked_hash, in_scope: true }
        })
        .collect();
    candidates.extend(tracked.into_iter().map(|(path, hash)| SyncCandidate {
        path,
        tracked_hash: Some(hash),
        in_scope: false,
    }));
    candidates.sort_by(|a, b| a.path.cmp(&b.path));
    candidates.dedup_by(|a, b| a.path == b.path);
    (candidates, files_checked)
}
