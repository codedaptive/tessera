//! `extract_one`: read, hash and extract one file of a cold build into a `FileBundle`.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use super::result_outcome::result_outcome;
use super::{kernel_error_entry, FileBundle, FileOutcome};
use ::extract_base::build_file_record;
use ::source_files::detect_language;
use ::extract::extract_file;
use ::extract::extract_markup_file;
use ::source_files::indexed_text;
use ::source_files::read_bounded_source;
use ::source_files::size_exceeded_error;
use ::extract_base::KernelError;
use ::source_files::SourceStat;
use ::extract_base::KERNEL_LANGUAGES;
use ::shared::ExtractionError;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::Severity;

/// The fork's per-file step of `indexAll`, for the file at `root`/`file_path` (`file_path` root-relative and
/// `/`-separated, as discovery gives it). The file is read without holding more than the size limit, its indexed
/// text hashed, its language detected from the path and the text (`overrides` is the project's extension map), and
/// the entry chosen: the kernel (`extract_file`) for `KERNEL_LANGUAGES`, `extract_markup_file` for every other
/// language (components, Razor, MyBatis XML, the file-level languages; a language it does not serve is recorded
/// with no nodes and a `no_extractor` warning). Every outcome but `Skipped` and `ReadError` carries a `FileRecord`
/// stamped `indexed_at`, and every node gets `indexed_at` as its `updated_at` (the decoder's own clock reading is
/// replaced, so a build with a fixed clock is reproducible); every reference without a file path or a language gets
/// the file's (a cold build and a sync both write the bundle as made here). A file whose extraction gave no result is
/// recorded with no nodes and its error; sync retries an in-scope, readable `parser_error` file even when its bytes
/// match, but other errors do not trigger a retry by themselves. A file's failure is in the bundle, never an error
/// of this function.
pub fn extract_one(root: &Path, file_path: &str, overrides: &HashMap<String, Language>, indexed_at: i64) -> FileBundle {
    let source = match read_bounded_source(&root.join(file_path)) {
        Ok(source) => source,
        Err(err) => return unrecorded(file_path, FileOutcome::ReadError, vec![read_error(file_path, &err)]),
    };
    let Some(text) = indexed_text(file_path, &source) else {
        return unrecorded(file_path, FileOutcome::Skipped, Vec::new());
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
        match run_entry(file_path, &text, language) {
            Ok(result) => (result_outcome(language, &result), result),
            Err(err) => {
                let errors = vec![kernel_error_entry(file_path, &err)];
                (
                    outcome_of(&err),
                    ExtractionResult {
                        errors,
                        ..ExtractionResult::default()
                    },
                )
            }
        }
    };
    recorded(file_path, &text, language, &source.stat, outcome, result, indexed_at)
}

/// The kernel for its languages; every other language goes to the markup entry, which serves the ones it has an
/// extractor for and refuses the rest with `NotMarkup`.
fn run_entry(file_path: &str, text: &str, language: Language) -> Result<ExtractionResult, KernelError> {
    if KERNEL_LANGUAGES.contains(&language) {
        extract_file(file_path, text, language)
    } else {
        extract_markup_file(file_path, text, language)
    }
}

fn outcome_of(err: &KernelError) -> FileOutcome {
    match err {
        KernelError::Defer(_) => FileOutcome::Deferred,
        KernelError::Unsupported(_) | KernelError::NotMarkup(_) => FileOutcome::Unsupported,
        KernelError::Failed(_) | KernelError::Decode(_) => FileOutcome::Failed,
    }
}

fn recorded(
    file_path: &str,
    text: &str,
    language: Language,
    stat: &SourceStat,
    outcome: FileOutcome,
    result: ExtractionResult,
    indexed_at: i64,
) -> FileBundle {
    let record = build_file_record(file_path, text, language, stat, &result, indexed_at);
    let mut nodes = result.nodes;
    for node in &mut nodes {
        node.updated_at = indexed_at;
    }
    // The fork's `filePath: ref.filePath ?? filePath, language: ref.language ?? language`: the store writes `''` and
    // `'unknown'` for a reference without them, and resolution then reads it as cross-language.
    let mut references = result.unresolved_references;
    for reference in &mut references {
        reference.file_path.get_or_insert_with(|| file_path.to_string());
        reference.language.get_or_insert(language);
    }
    FileBundle {
        path: file_path.to_string(),
        outcome,
        nodes,
        edges: result.edges,
        references,
        record: Some(record),
        errors: result.errors,
    }
}

fn unrecorded(file_path: &str, outcome: FileOutcome, errors: Vec<ExtractionError>) -> FileBundle {
    FileBundle {
        path: file_path.to_string(),
        outcome,
        nodes: Vec::new(),
        edges: Vec::new(),
        references: Vec::new(),
        record: None,
        errors,
    }
}

/// The fork's `read_error` entry for a file it could not read.
fn read_error(file_path: &str, err: &io::Error) -> ExtractionError {
    ExtractionError {
        message: format!("Failed to read file: {err}"),
        file_path: Some(file_path.to_string()),
        line: None,
        column: None,
        severity: Severity::Error,
        code: Some("read_error".to_string()),
    }
}
