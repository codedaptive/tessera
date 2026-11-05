//! `merge_candidates`: merge discovered paths and tracked records into a reconcile's candidates.

use std::collections::BTreeMap;

use super::sync_candidate::SyncCandidate;
use crate::extract::SourceStat;

/// Every discovered path is in scope; tracked paths discovery omits are out of scope. Sort by path and keep each
/// path once, carrying its tracked hash and optional stat. A caller doing a full-content status scan supplies no
/// stats, while reconciliation supplies the file record's size and mtime.
pub(super) fn merge_candidates(
    paths: Vec<String>,
    tracked: Vec<(String, String, Option<SourceStat>)>,
) -> Vec<SyncCandidate> {
    let mut tracked: BTreeMap<String, (String, Option<SourceStat>)> =
        tracked.into_iter().map(|(path, hash, stat)| (path, (hash, stat))).collect();
    let mut candidates: Vec<SyncCandidate> = paths
        .into_iter()
        .map(|path| {
            let (tracked_hash, tracked_stat) = match tracked.remove(&path) {
                Some((hash, stat)) => (Some(hash), stat),
                None => (None, None),
            };
            SyncCandidate { path, tracked_hash, tracked_stat, in_scope: true }
        })
        .collect();
    candidates.extend(tracked.into_iter().map(|(path, (hash, stat))| SyncCandidate {
        path,
        tracked_hash: Some(hash),
        tracked_stat: stat,
        in_scope: false,
    }));
    candidates.sort_by(|a, b| a.path.cmp(&b.path));
    candidates.dedup_by(|a, b| a.path == b.path);
    candidates
}
