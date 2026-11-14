//! `index_health`: the indexed files whose symbols are missing although their content hash is current.

use ::extract_base::FILE_LEVEL_LANGUAGES;
use ::shared::{ExtractionError, FileRecord, IndexHealth, Severity};

/// The fork's `getIndexHealth` (`4fdda779`, `src/index.ts`:2992-3013) over its files with no nodes or with errors
/// (`src/db/queries.ts`:4426); a file with nodes and no errors falls through every branch. A file with a
/// `parser_error`, stored while its grammar could not load (`src/extraction/grammars.ts`:911-913,
/// `hasGrammarLoadFailure`), needs a re-index. A file with no nodes is skipped when its language is file-level only.
/// Otherwise, by S-142 and the fork's rule (`4fdda779`, `src/index.ts`:3000-3006), it has parse errors when any
/// error is at `Severity::Error` or has the `parse_error` code, so a `kernel_cancelled` row, stored at
/// `Severity::Error`, counts as a parse error; only a file with no nodes and no error recorded needs a re-index.
/// A file with nodes has parse errors when one is a `parse_error`. Both lists are sorted by path, whatever the input
/// order.
pub(crate) fn index_health(files: &[FileRecord]) -> IndexHealth {
    let is_parse_error = |error: &ExtractionError| error.code.as_deref() == Some("parse_error");
    let is_grammar_load_failure = |error: &ExtractionError| error.code.as_deref() == Some("parser_error");
    let mut health = IndexHealth::default();
    for file in files {
        let errors = file.errors.as_deref().unwrap_or_default();
        if errors.iter().any(is_grammar_load_failure) {
            health.needs_reindex.push(file.path.clone());
        } else if file.node_count == 0 {
            if FILE_LEVEL_LANGUAGES.contains(&file.language) {
                continue;
            }
            if errors.is_empty() {
                health.needs_reindex.push(file.path.clone());
            } else if errors.iter().any(|error| error.severity == Severity::Error || is_parse_error(error)) {
                health.parse_errors.push(file.path.clone());
            }
        } else if errors.iter().any(is_parse_error) {
            health.parse_errors.push(file.path.clone());
        }
    }
    health.needs_reindex.sort();
    health.parse_errors.sort();
    health
}
