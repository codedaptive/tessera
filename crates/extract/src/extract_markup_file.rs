//! `extract_markup_file`: markup/file-level routes and grammar-driven Erlang extraction beside the kernel.

use super::extract_markup_file_with::extract_markup_file_with;
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::ExtractionResult;
use ::shared::Language;

/// Extract `content` (the text of `file_path`) as `language` through the markup and file-level routes: Svelte, Vue and
/// Astro components, Razor views and Blazor components, Liquid templates and Shopify JSON templates, and XML through
/// the MyBatis extractor; yaml, twig and properties (`FILE_LEVEL_LANGUAGES`) as an empty result; Erlang through the
/// native grammar-driven walker. Never cancelled; `extract_language_source_with` is the entry that takes an
/// `ExtractCancel`.
///
/// Errors: any other language, the kernel's included, is `KernelError::NotMarkup`.
pub fn extract_markup_file(file_path: &str, content: &str, language: Language) -> Result<ExtractionResult, KernelError> {
    extract_markup_file_with(file_path, content, language, &ExtractCancel::new())
}
