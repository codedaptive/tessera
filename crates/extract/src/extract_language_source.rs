//! Per-file language extraction with a walker fallback for supported kernel deferrals.

use super::walker_fallback::walker_fallback;
use super::{extract_file, extract_markup_file};
use ::extract_base::{KernelError, KERNEL_LANGUAGES};
use ::shared::{ExtractionResult, Language};

/// Extract the language part of the fork's `extractFromSource`: kernel languages use `extract_file`,
/// and other languages use `extract_markup_file`. A kernel `Defer` tries the language's error-recovering
/// walker when available, as in `src/extraction/tree-sitter.ts:10238-10251` at 4fdda779; other errors,
/// and deferrals without a walker, are returned unchanged.
///
/// This entry does not append framework contributions. Sync's `extract_one` owns that step;
/// it does not yet call this entry.
pub fn extract_language_source(
    file_path: &str,
    content: &str,
    language: Language,
) -> Result<ExtractionResult, KernelError> {
    if KERNEL_LANGUAGES.contains(&language) {
        extract_file(file_path, content, language).or_else(|err| walker_fallback(file_path, content, language, err))
    } else {
        extract_markup_file(file_path, content, language)
    }
}
