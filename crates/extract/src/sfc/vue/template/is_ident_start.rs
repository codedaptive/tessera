//! `is_ident_start`: the fork's `IDENT_START` (`src/extraction/vue-template-calls.ts`).

/// Whether `b` may start a JavaScript identifier as the fork reads one: `[A-Za-z_$]`. A `None` (past the text)
/// may not.
pub(crate) fn is_ident_start(b: Option<&u8>) -> bool {
    b.is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_' || b == b'$')
}
