//! Whether a Pascal name is one Delphi's conventions give to data (the fork's PASCAL_DATA_NAME,
//! tree-sitter.ts:809-814).

/// `/^(?:F[A-Z][a-z]|[TE][A-Z][a-z]|[A-Z][A-Z0-9_]*$)/`: a field (`FCount`), a type (`TList`, `EAbort`) or a
/// constant (`MAX_PATH`, `CRLF`), never a routine. A C library's functions keep their own case (`ERR_get_error`).
pub(crate) fn is_pascal_data_name(name: &str) -> bool {
    let b = name.as_bytes();
    let prefixed =
        b.len() >= 3 && matches!(b[0], b'F' | b'T' | b'E') && b[1].is_ascii_uppercase() && b[2].is_ascii_lowercase();
    let constant = b.first().is_some_and(u8::is_ascii_uppercase)
        && b.iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == b'_');
    prefixed || constant
}
