//! `stored_not_indexed_count`: how many indexed files the `not-indexed` reason counts.

use ::store::{FileReads, StoreError};

/// The indexed files SPEC-codegraph-server rule 46's `not-indexed` reason counts: store's failed-parse and
/// needs-reindex files (`FileReads::failed_parse_count`), the files no extractor reads
/// (`FileReads::no_extractor_count`) and the files read only by the fallback walker
/// (`FileReads::fallback_only_count`). Store keeps the three counts disjoint, so each file is counted once;
/// `unheld_paths` adds the paths a sparse folder with no base does not hold.
pub fn stored_not_indexed_count(reads: &dyn FileReads) -> Result<usize, StoreError> {
    Ok(reads.failed_parse_count()? + reads.no_extractor_count()? + reads.fallback_only_count()?)
}
