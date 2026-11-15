//! `parsed_by_language`: files with symbols per language, for the languages expected to yield symbols.

use ::extract_base::FILE_LEVEL_LANGUAGES;
use ::shared::Language;

/// `(language name, parsed)` from the store's `(language, files, parsed)` counts, in input order, keeping only the
/// languages the fork's `yieldsSymbols` (src/extraction/grammars.ts) expects symbols from: not the file-level
/// languages, `xml` (only MyBatis mappers yield anything) or `unknown`.
pub(super) fn parsed_by_language(counts: Vec<(Language, usize, usize)>) -> Vec<(String, usize)> {
    counts
        .into_iter()
        .filter(|(language, _, _)| {
            !FILE_LEVEL_LANGUAGES.contains(language) && !matches!(language, Language::Xml | Language::Unknown)
        })
        .map(|(language, _, parsed)| (language.as_str().to_string(), parsed))
        .collect()
}
