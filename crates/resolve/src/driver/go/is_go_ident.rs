//! `is_go_ident`: whether a name is one Go identifier.

use super::is_go_ident_byte;

/// Whether `name` is an ASCII letter or `_` followed by ASCII word characters (fork `/^[A-Za-z_]\w*$/`,
/// `src/resolution/name-matcher.ts:3099`, whose `\w` is ASCII).
pub(crate) fn is_go_ident(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(is_go_ident_byte)
}
