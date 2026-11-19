//! The grammar-driven walker stamped with the current time and timed: the one place a walk's Ok result is stamped and timed.

use super::{extract_tree_sitter_with, LanguageExtractor};
use crate::markup::now_ms;
use crate::{ExtractCancel, KernelError};
use ::shared::ExtractionResult;
use std::time::Instant;

/// `extract_tree_sitter_with` with `updated_at` set to now, and `duration_ms` set to the walk's elapsed milliseconds
/// when it returns a result. A cancel returns `Err(KernelError::Cancelled)` as the walk does.
pub fn extract_tree_sitter_timed(
    path: &str,
    source: &str,
    extractor: &dyn LanguageExtractor,
    cancel: &ExtractCancel,
) -> Result<ExtractionResult, KernelError> {
    let start = Instant::now();
    let mut result = extract_tree_sitter_with(path, source, extractor, cancel, now_ms())?;
    result.duration_ms = start.elapsed().as_secs_f64() * 1000.0;
    Ok(result)
}
