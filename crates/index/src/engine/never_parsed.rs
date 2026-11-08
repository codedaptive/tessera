//! `never_parsed`: whether a tracked file needs extraction even when its bytes match.

use ::shared::FileRecord;

/// A `parser_error` marks a grammar-load failure, not a deterministic parse error
/// (`4fdda779`, `src/extraction/grammars.ts`:911-913, `hasGrammarLoadFailure`).
pub(super) fn never_parsed(record: &FileRecord) -> bool {
    record.errors.as_ref().is_some_and(|errors| {
        errors.iter().any(|error| error.code.as_deref() == Some("parser_error"))
    })
}
