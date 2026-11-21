//! `parsed_by_language`: files with symbols per language, for the languages expected to yield symbols.

use ::shared::Language;

/// `(language name, parsed)` from the store's `(language, files, parsed)` counts, in input order, keeping only the
/// languages `extract_base::yields_symbols` accepts (the fork's `yieldsSymbols`, src/extraction/grammars.ts).
pub(super) fn parsed_by_language(counts: Vec<(Language, usize, usize)>) -> Vec<(String, usize)> {
    counts
        .into_iter()
        .filter(|(language, _, _)| ::extract_base::yields_symbols(*language))
        .map(|(language, _, parsed)| (language.as_str().to_string(), parsed))
        .collect()
}
