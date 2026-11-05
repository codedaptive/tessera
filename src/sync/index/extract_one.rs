//! `extract_one`: read, hash and extract one file of a cold build into a `FileBundle`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use super::kernel_error_outcome::kernel_error_outcome;
use super::read_error_entry::read_error_entry;
use super::recorded_bundle::recorded_bundle;
use super::result_outcome::result_outcome;
use super::unrecorded_bundle::unrecorded_bundle;
use super::{kernel_error_entry, FileBundle, FileOutcome};
use crate::extract::{
    detect_language, extract_from_source, indexed_text, read_bounded_source, size_exceeded_error,
};
use crate::resolve::frameworks::FrameworkResolver;
use crate::shared::{ExtractionResult, Language};

/// The fork's per-file step of `indexAll`, for the file at `root`/`file_path` (`file_path` root-relative and
/// `/`-separated, as discovery gives it). The file is read without holding more than the size limit, its indexed
/// text hashed, its language detected from the path and the text (`overrides` is the project's extension map), and
/// `extract_from_source` runs the language step, retries a kernel defer with the Swift/Rust/C/C++ walker when
/// available, then appends the given frameworks' nodes and references, as the fork's parse handoff does
/// (`4fdda779`, `src/extraction/index.ts`:2618-2622). A language no extractor serves is recorded with no nodes
/// and a `no_extractor` warning. Every outcome but `Skipped` and `ReadError` carries a `FileRecord`
/// stamped `indexed_at`, and every node gets `indexed_at` as its `updated_at` (the decoder's own clock reading is
/// replaced, so a build with a fixed clock is reproducible). A file whose extraction gave no result is recorded with
/// no nodes and its error, so a later sync does not retry it until it changes. A file's failure is in the bundle,
/// never an error of this function.
pub fn extract_one(
    root: &Path,
    file_path: &str,
    overrides: &HashMap<String, Language>,
    indexed_at: i64,
    frameworks: &[Arc<dyn FrameworkResolver>],
) -> FileBundle {
    let source = match read_bounded_source(&root.join(file_path)) {
        Ok(source) => source,
        Err(err) => {
            return unrecorded_bundle(
                file_path,
                FileOutcome::ReadError,
                vec![read_error_entry(file_path, &err)],
            )
        }
    };
    let Some(text) = indexed_text(file_path, &source) else {
        return unrecorded_bundle(file_path, FileOutcome::Skipped, Vec::new());
    };
    let language = detect_language(file_path, Some(&text), Some(overrides), Some(root));
    let (outcome, result) = if source.bytes.is_none() {
        let errors = vec![size_exceeded_error(file_path, source.stat.size)];
        (
            FileOutcome::Oversize,
            ExtractionResult {
                errors,
                ..ExtractionResult::default()
            },
        )
    } else {
        match extract_from_source(file_path, &text, language, frameworks) {
            Ok(result) => (result_outcome(language, &result), result),
            Err(err) => {
                let errors = vec![kernel_error_entry(file_path, &err)];
                (
                    kernel_error_outcome(&err),
                    ExtractionResult {
                        errors,
                        ..ExtractionResult::default()
                    },
                )
            }
        }
    };
    recorded_bundle(
        file_path,
        &text,
        language,
        &source.stat,
        outcome,
        result,
        indexed_at,
    )
}
