//! `stored_not_indexed_count`: how many files the `not-indexed` reason counts from what the index holds.

use ::store::{FileReads, StoreError, SyncReads};

/// The metadata keys holding the last whole-tree walk's counts of ignored paths and passed-over files. Sync writes
/// them (`crates/index/src/status_facts/not_indexed_ignored_paths_key.rs` and `not_indexed_passed_over_key.rs`, from
/// `finish_index_build`, `finish_sync` and `fold_stamp`); the strings are written out here because tools takes no
/// dependency on the `index` crate.
const IGNORED_PATHS_KEY: &str = "not_indexed_ignored_paths";
const PASSED_OVER_KEY: &str = "not_indexed_passed_over";

/// The files SPEC-codegraph-server rule 46's `not-indexed` reason counts from what the index holds: store's
/// failed-parse and needs-reindex files (`FileReads::failed_parse_count`), the files no extractor reads
/// (`FileReads::no_extractor_count`), the files read only by the fallback walker (`FileReads::fallback_only_count`),
/// and the last whole-tree walk's paths the index ignores and files discovery passed over for their extension (the
/// metadata keys above). Store keeps the three file counts disjoint, and passed-over files are never stored, so they
/// do not overlap the no-extractor count: each file is counted once. `metadata` answers from the topmost layer that
/// holds a key, else the base (`SyncReads` on an overlay); a key absent everywhere, or whose value is not a whole
/// number, adds 0. `unheld_paths` adds the paths a sparse folder with no base does not hold.
pub fn stored_not_indexed_count(files: &dyn FileReads, metadata: &dyn SyncReads) -> Result<usize, StoreError> {
    let stored = files.failed_parse_count()? + files.no_extractor_count()? + files.fallback_only_count()?;
    Ok(stored + walk_count(metadata, IGNORED_PATHS_KEY)? + walk_count(metadata, PASSED_OVER_KEY)?)
}

/// The whole number stored under `key`, or 0 when it is absent or does not parse.
fn walk_count(metadata: &dyn SyncReads, key: &str) -> Result<usize, StoreError> {
    Ok(metadata.metadata(key)?.and_then(|value| value.parse::<usize>().ok()).unwrap_or(0))
}
