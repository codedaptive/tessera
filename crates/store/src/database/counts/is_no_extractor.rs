//! `is_no_extractor`: whether a stored file is one SPEC rule 46 (b) counts, stored with no symbols because no
//! extractor reads its language.

/// A file with no nodes whose errors hold a `no_extractor` entry and that `::shared::missing_symbols` does not mark.
/// The writer is index's `kernel_error_entry` (crates/index/src/index/kernel_error_entry.rs:28-32): extraction's
/// `KernelError::NotMarkup` becomes a `no_extractor` entry at `Severity::Warning`, stored through `extract_one_with`
/// with no nodes. The `missing_symbols` clause keeps this rule disjoint from `failed_parse_count`, which counts the
/// files `missing_symbols` marks, so a file is counted once whichever clause of SPEC rule 46 it falls under.
pub(in crate::database) fn is_no_extractor(file: &::shared::FileRecord) -> bool {
    file.node_count == 0
        && file.errors.as_deref().unwrap_or_default().iter().any(|error| error.code.as_deref() == Some("no_extractor"))
        && ::shared::missing_symbols(file).is_none()
}
