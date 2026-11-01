//! `count_bundle`: add one file's outcome to a build's result.

use super::{FileBundle, FileOutcome, IndexResult};

/// Counts `bundle` under its outcome and appends its errors and warnings to `result.errors`. Row counts are not
/// touched: they come from what the store reports it wrote.
pub(in crate::sync) fn count_bundle(result: &mut IndexResult, bundle: &FileBundle) {
    match bundle.outcome {
        FileOutcome::Indexed | FileOutcome::Oversize => result.files_indexed += 1,
        FileOutcome::Unsupported => result.files_unsupported += 1,
        FileOutcome::Skipped => result.files_skipped += 1,
        FileOutcome::Deferred | FileOutcome::Failed | FileOutcome::ReadError => result.files_errored += 1,
    }
    result.errors.extend(bundle.errors.iter().cloned());
}
