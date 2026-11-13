//! `extract_markup_file`: markup/file-level routes and grammar-driven Erlang extraction beside the kernel.

use super::extract_markup_file_with::extract_markup_file_with;
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::ExtractionResult;
use ::shared::Language;

/// `extract_markup_file_with` (the routes, the result and the errors) with a token that is never set: never
/// cancelled.
pub fn extract_markup_file(file_path: &str, content: &str, language: Language) -> Result<ExtractionResult, KernelError> {
    extract_markup_file_with(file_path, content, language, &ExtractCancel::new())
}
