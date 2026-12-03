//! `failed_parse_count`: how many indexed files failed to parse.

use ::shared::Severity;
use ::store::{FileReads, StoreError};

/// The number of indexed files with an error-severity extraction error: the count the `not-indexed` reason gives
/// (SPEC-codegraph-server rule 46). A file whose record carries only warnings was indexed and does not count.
pub fn failed_parse_count(reads: &dyn FileReads) -> Result<usize, StoreError> {
    Ok(reads
        .all_files()?
        .iter()
        .filter(|file| file.errors.iter().flatten().any(|error| error.severity == Severity::Error))
        .count())
}
