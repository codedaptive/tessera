//! `finish_index_build`: a successful cold build's closing metadata, written as the job's finish.

use std::path::Path;
use std::time::SystemTime;

use super::stamp_frameworks::stamp_frameworks;
use super::{stamp_index_build, stamp_index_state, stamp_module_config_snapshot, IndexResult};
use crate::{finish_git_index_state, GitIndexSnapshot, SCOPE_DIGEST_KEY};
use ::repo_state::Vcs;
use ::store::{Store, StoreBatch, StoreError};

/// The end of a cold build that succeeded (server spec rules 52 and 56): collects, in this order, the module-config
/// snapshot (`stamp_module_config_snapshot`), the frameworks (`stamp_frameworks`, over `scanned`, `frameworks` and
/// `markers`), the git state as a full write when `git` is given (`finish_git_index_state`, no retries), the scope
/// digest under `SCOPE_DIGEST_KEY` when `scope_digest` is given (server spec rule 11), each `not_indexed` pair (the
/// walk's counts of ignored paths and of files passed over, server spec rule 46), the build stamp
/// (`stamp_index_build`) and how the build ended (`stamp_index_state`), and writes them all in one
/// `Store::finish_index_job` with no rows, stamped `indexed_at`. That one transaction raises the write count, clears
/// the incomplete mark and moves `Store::revision`, so it must be the build's last store write before the search
/// sidecar's stamp. Its error is returned, and then none of the pairs is written.
#[allow(clippy::too_many_arguments)] // the store, root and result, the three detection inputs, the git state, the
// scope digest and the not-indexed counts.
pub(crate) fn finish_index_build(
    store: &Store,
    root: &Path,
    git: Option<(&dyn Vcs, &GitIndexSnapshot)>,
    scope_digest: Option<&str>,
    scanned: &[String],
    frameworks: &[String],
    markers: &[(String, Option<(SystemTime, u64)>)],
    result: &IndexResult,
    not_indexed: &[(&str, String)],
    indexed_at: i64,
) -> Result<(), StoreError> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut push = |key: &str, value: &str| pairs.push((key.to_string(), value.to_string()));
    stamp_module_config_snapshot(store, root, &mut push);
    stamp_frameworks(store, root, scanned, frameworks, markers, &mut push);
    if let Some((vcs, snapshot)) = git {
        for (key, value) in finish_git_index_state(vcs, root, snapshot, true, &[]) {
            push(key, &value);
        }
    }
    if let Some(digest) = scope_digest {
        push(SCOPE_DIGEST_KEY, digest);
    }
    for (key, value) in not_indexed {
        push(key, value);
    }
    stamp_index_build(result, &mut push);
    stamp_index_state(result, &mut push);
    let metadata: Vec<(&str, &str)> = pairs.iter().map(|(key, value)| (key.as_str(), value.as_str())).collect();
    store.finish_index_job(&StoreBatch::default(), &metadata, indexed_at).map(|_| ())
}
