//! The Delphi type-naming convention the fork's chain encodings gate on (`/^[TI][A-Z]/`, tree-sitter.ts:9501, 9632).

/// Whether `name` starts like a Delphi class (`TFoo`) or interface (`IFoo`).
pub(crate) fn is_delphi_type_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() >= 2 && matches!(bytes[0], b'T' | b'I') && bytes[1].is_ascii_uppercase()
}
