//! `is_ident_part`: pascal-preparse.ts:123.

/// Whether `c` continues an identifier: an ASCII letter or digit, `_` or any non-ASCII unit (not `&`).
pub(crate) fn is_ident_part(c: u16) -> bool {
    (65..=90).contains(&c) || (97..=122).contains(&c) || c == 95 || (48..=57).contains(&c) || c >= 128
}
