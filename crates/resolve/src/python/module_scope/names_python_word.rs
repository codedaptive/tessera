//! Whether Python text spells a name as a word of its own.

/// Whether `text` spells `name` as a word of its own, the fork's `(?<![\w.])<name>\b(?!\s*[.\[])`
/// (name-matcher.ts:658): not after a word character or `.` (an attribute), ending at a word boundary, and not
/// followed, after any whitespace, by `.` or `[` (the name read, not bound). `\w` and `\b` are ASCII, as in
/// JavaScript. Rust's regex has no look-behind or look-ahead, so each place `name` starts is checked by hand.
pub(crate) fn names_python_word(text: &str, name: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .any(|at| {
            if !text[at..].starts_with(name) {
                return false;
            }
            let before = text[..at].chars().next_back();
            let rest = &text[at + name.len()..];
            let last = name.chars().next_back().or(before);
            !before.is_some_and(|c| is_word(c) || c == '.')
                && last.is_some_and(is_word) != rest.chars().next().is_some_and(is_word)
                && !matches!(rest.trim_start().chars().next(), Some('.' | '['))
        })
}
