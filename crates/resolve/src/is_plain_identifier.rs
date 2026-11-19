//! `is_plain_identifier`: whether a name is one plain identifier.

/// The fork's `^[A-Za-z_$][\w$]*$` (`name-matcher.ts:4326`, `14550-14551`, `14566`): an ASCII letter, `_` or `$`,
/// then ASCII word characters or `$`. JavaScript's `\w` is ASCII-only, so a non-ASCII letter is not one.
pub(crate) fn is_plain_identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}
