//! Per-file language extraction with a walker fallback for supported kernel deferrals, never cancelled.

use super::extract_language_source_with;
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{ExtractionResult, Language};

/// `extract_language_source_with` with a token that is never set: never cancelled.
pub fn extract_language_source(
    file_path: &str,
    content: &str,
    language: Language,
) -> Result<ExtractionResult, KernelError> {
    extract_language_source_with(file_path, content, language, &ExtractCancel::new())
}
