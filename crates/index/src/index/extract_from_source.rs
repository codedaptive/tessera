//! Per-file language extraction followed by framework contributions.

use std::sync::Arc;

use super::append_frameworks::append_frameworks;
use ::extract::extract_language_source;
use ::extract_base::KernelError;
use ::resolve::frameworks::FrameworkResolver;
use ::shared::{ExtractionResult, Language};

/// Run the language step, then append frameworks in the supplied detection order, as the fork's
/// `extractFromSource` does (`4fdda779`, `src/extraction/tree-sitter.ts`:10238-10284).
/// A language error returns unchanged without running frameworks; their input is the original text.
pub(crate) fn extract_from_source(
    file_path: &str,
    content: &str,
    language: Language,
    frameworks: &[Arc<dyn FrameworkResolver>],
) -> Result<ExtractionResult, KernelError> {
    let mut result = extract_language_source(file_path, content, language)?;
    append_frameworks(&mut result, file_path, content, language, frameworks);
    Ok(result)
}
