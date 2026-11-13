//! The never-cancelled form of the grammar-driven walker.

use super::{extract_tree_sitter_with, LanguageExtractor};
use crate::ExtractCancel;
use ::shared::ExtractionResult;

/// `extract_tree_sitter_with` under a token nobody else holds, so the extraction always runs to the end.
pub fn extract_tree_sitter(
    path: &str,
    source: &str,
    extractor: &dyn LanguageExtractor,
) -> ExtractionResult {
    match extract_tree_sitter_with(path, source, extractor, &ExtractCancel::new()) {
        Ok(result) => result,
        Err(error) => unreachable!("a cancel token nobody else holds is never set: {error}"),
    }
}
