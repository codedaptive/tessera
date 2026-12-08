//! `is_fallback_only`: whether a file was read only by the fallback walker.

use super::is_no_extractor::is_no_extractor;

/// The errors-entry code that marks a file read only by the fallback walker. No shared constant names extraction
/// codes; the writers use the same literal.
const FALLBACK_ONLY: &str = "fallback_only";

/// A file whose errors hold a `fallback_only` entry, that `::shared::missing_symbols` does not mark and that
/// `is_no_extractor` does not mark. Extract's `build_file_record` (crates/extract-base/src/build_file_record.rs),
/// which index calls for each file it extracts, stores the entry at `Severity::Warning` on a file the fallback walker
/// read. There is no node-count condition: a fallback-walked file keeps the
/// nodes the walker found (crates/extract/src/walker_fallback.rs). The two exclusions keep this rule disjoint from
/// `failed_parse_count` and `no_extractor_count`, so a file is counted once whichever count it falls under (SPEC
/// rule 46).
pub(in crate::database) fn is_fallback_only(file: &::shared::FileRecord) -> bool {
    file.errors.as_deref().unwrap_or_default().iter().any(|error| error.code.as_deref() == Some(FALLBACK_ONLY))
        && ::shared::missing_symbols(file).is_none()
        && !is_no_extractor(file)
}
