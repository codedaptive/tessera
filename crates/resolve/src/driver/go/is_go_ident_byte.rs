//! `is_go_ident_byte`: whether a byte can be part of an ASCII Go identifier.

/// `[0-9A-Za-z_]`, the fork's `isGoIdentChar` (`src/resolution/name-matcher.ts:3421-3423`) and JavaScript's `\w`.
pub(super) fn is_go_ident_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}
