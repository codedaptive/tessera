//! `sqlite_like`: SQLite's `text LIKE pattern` with no `ESCAPE`, as the fork's LIKE fallback runs it.

/// Whether `text` matches `pattern` as SQLite's built-in LIKE decides (sqlite3.c `patternCompare`, the default
/// `case_sensitive_like = OFF`): `%` matches any run of characters, empty included, `_` exactly one character, and
/// every other character itself, ignoring case for ASCII letters only (`é` never matches `É`). Characters are code
/// points, as SQLite reads UTF-8. There is no escape: the fork passes the query in as it is, so a `%` or `_` the
/// user typed is a wildcard.
pub(super) fn sqlite_like(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0, 0);
    // The last `%` seen and the text position it is being tried at: on a mismatch the `%` takes one more character.
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        if p < pattern.len() && pattern[p] == '%' {
            star = Some((p, t));
            p += 1;
        } else if p < pattern.len() && (pattern[p] == '_' || same(pattern[p], text[t])) {
            p += 1;
            t += 1;
        } else if let Some((star_p, star_t)) = star {
            p = star_p + 1;
            t = star_t + 1;
            star = Some((star_p, star_t + 1));
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|&c| c == '%')
}

/// SQLite's LIKE character test: equal, or both ASCII and equal once lowercased.
fn same(a: char, b: char) -> bool {
    a == b || (a.is_ascii() && b.is_ascii() && a.eq_ignore_ascii_case(&b))
}
