//! `is_routine_keyword`: the fork's `ROUTINE_KEYWORDS` (pascal-preparse.ts:63).

/// Whether `word`, lowercased, starts a routine header.
pub(crate) fn is_routine_keyword(word: &str) -> bool {
    matches!(word, "procedure" | "function" | "constructor" | "destructor" | "operator")
}
