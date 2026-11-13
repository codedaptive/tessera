//! The fork's plain-name tests: `[A-Za-z_$][\w$]*` and PascalCase (4fdda779 frameworks/react.ts:2374-2376).

/// The length of the identifier at the start of `s` (`[A-Za-z_$][\w$]*`), 0 when none starts there.
pub(super) fn identifier_len(s: &str) -> usize {
    let b = s.as_bytes();
    if !b
        .first()
        .is_some_and(|&c| c.is_ascii_alphabetic() || c == b'_' || c == b'$')
    {
        return 0;
    }
    1 + b[1..]
        .iter()
        .take_while(|&&c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$')
        .count()
}

/// Whether `s` is one identifier and nothing else (`^[A-Za-z_$][\w$]*$`).
pub(super) fn is_identifier(s: &str) -> bool {
    !s.is_empty() && identifier_len(s) == s.len()
}

/// `^[A-Z][a-zA-Z0-9]*$`.
pub(super) fn is_pascal_case(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && s.bytes().all(|c| c.is_ascii_alphanumeric())
}
