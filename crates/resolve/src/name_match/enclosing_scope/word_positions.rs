//! `word_positions`: where a name is written as a whole word.

/// The fork's `[\w$]`: JavaScript's `\w` is ASCII-only.
pub(super) fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

/// The byte offsets, left to right and not overlapping, at which `word` is written in `text` with no `[\w$]` character
/// on either side: the matches of the fork's global `(?<![\w$])word(?![\w$])` (`name-matcher.ts:14219`, `:14314`,
/// `:14465`), which the `regex` crate cannot write (it has no lookaround). An empty `word` is written nowhere.
pub(super) fn word_positions(text: &str, word: &str) -> Vec<usize> {
    let mut found = Vec::new();
    if word.is_empty() {
        return found;
    }
    let mut from = 0;
    while let Some(at) = text[from..].find(word).map(|i| i + from) {
        let end = at + word.len();
        if !text[..at].chars().next_back().is_some_and(is_word) && !text[end..].chars().next().is_some_and(is_word) {
            found.push(at);
            from = end;
        } else {
            from = at + text[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    found
}
