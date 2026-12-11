//! `is_size_exceeded`: whether a file is stored with no symbols because it is over the source size limit.

use super::is_fallback_only::is_fallback_only;
use super::is_no_extractor::is_no_extractor;

/// The errors-entry code that marks a file over the size limit. No shared constant names extraction codes; the
/// writer uses the same literal.
const SIZE_EXCEEDED: &str = "size_exceeded";

/// A file with no nodes whose errors hold a `size_exceeded` entry, that `::shared::missing_symbols` does not mark and
/// that neither `is_no_extractor` nor `is_fallback_only` marks. The writer is source-files'
/// `size_exceeded_error` (crates/source-files/src/limits/size_exceeded_error.rs): the entry is stored at
/// `Severity::Warning` on a file kept with no nodes. The three exclusions keep this rule disjoint from
/// `failed_parse_count`, `no_extractor_count` and `fallback_only_count`, so a file is counted once whichever count it
/// falls under (SPEC rule 46).
pub(in crate::database) fn is_size_exceeded(file: &::shared::FileRecord) -> bool {
    file.node_count == 0
        && file.errors.as_deref().unwrap_or_default().iter().any(|error| error.code.as_deref() == Some(SIZE_EXCEEDED))
        && ::shared::missing_symbols(file).is_none()
        && !is_no_extractor(file)
        && !is_fallback_only(file)
}
