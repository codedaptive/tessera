//! `ident_end`: the `wordEnd` helper of the fork's `scanExpression` (`src/extraction/vue-template-calls.ts`).

/// The offset just past the run of `[\w$]` units (the fork's `IDENT_CHAR`) starting at `at` in `s`, not past `end`.
pub(crate) fn ident_end(s: &[u8], mut at: usize, end: usize) -> usize {
    while at < end && (s[at].is_ascii_alphanumeric() || s[at] == b'_' || s[at] == b'$') {
        at += 1;
    }
    at
}
