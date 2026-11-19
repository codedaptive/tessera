//! The grammar-driven walker stamped with the current time and timed: the one place a walk's Ok result is stamped and
//! timed, and where the `CODEGRAPH_VALUE_REFS` switch is read from the environment.

use super::{extract_tree_sitter_with, LanguageExtractor};
use crate::markup::now_ms;
use crate::{ExtractCancel, KernelError};
use ::shared::ExtractionResult;
use std::time::Instant;

/// `extract_tree_sitter_with` with `updated_at` set to now, `value_refs` on unless `CODEGRAPH_VALUE_REFS` is `0`,
/// and `duration_ms` set to the walk's elapsed milliseconds when it returns a result. A cancel returns
/// `Err(KernelError::Cancelled)` as the walk does.
pub fn extract_tree_sitter_timed(
    path: &str,
    source: &str,
    extractor: &dyn LanguageExtractor,
    cancel: &ExtractCancel,
) -> Result<ExtractionResult, KernelError> {
    let start = Instant::now();
    let mut result = extract_tree_sitter_with(
        path,
        source,
        extractor,
        cancel,
        now_ms(),
        std::env::var_os("CODEGRAPH_VALUE_REFS").is_none_or(|value| value != "0"),
    )?;
    result.duration_ms = start.elapsed().as_secs_f64() * 1000.0;
    Ok(result)
}
