//! `extract_markup_file`: one file of a language the kernel does not extract, through the fork's TypeScript-side
//! route for it.

use super::mybatis::extract_mybatis;
use super::{KernelError, FILE_LEVEL_LANGUAGES};
use crate::shared::{ExtractionResult, Language};

/// Extract `content` (the text of `file_path`) as `language` the way the fork's `extractFromSource`
/// (`src/extraction/tree-sitter.ts`) does for four of the `TS_SIDE_LANGUAGES`: XML through the MyBatis
/// extractor (a file node, and for a mapper file its statements, includes and `contains` edges); yaml, twig and
/// properties (`FILE_LEVEL_LANGUAGES`) as an empty result with `duration_ms` 0, as the fork's file-level branch
/// returns. This sits beside `extract_file`, which keeps the kernel's languages. The fork's framework extractors
/// that run after either route are not applied here.
///
/// Errors: any other language, the kernel's included, is `KernelError::Unsupported`.
pub fn extract_markup_file(file_path: &str, content: &str, language: Language) -> Result<ExtractionResult, KernelError> {
    if language == Language::Xml {
        return Ok(extract_mybatis(file_path, content));
    }
    if FILE_LEVEL_LANGUAGES.contains(&language) {
        return Ok(ExtractionResult::default());
    }
    Err(KernelError::Unsupported(language))
}
