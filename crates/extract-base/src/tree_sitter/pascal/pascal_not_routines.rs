//! The bare Pascal names that are never a project routine's call (the fork's PASCAL_NOT_ROUTINES,
//! tree-sitter.ts:779-780).

/// `Self`, `Result`, the boolean and nil literals and the flow intrinsics, lowercased.
pub(crate) const PASCAL_NOT_ROUTINES: [&str; 8] =
    ["self", "result", "true", "false", "nil", "exit", "break", "continue"];

/// Whether `lowered` (already lowercased, as the fork's `PASCAL_NOT_ROUTINES.has` takes it) is one of them.
pub(crate) fn is_pascal_not_routine(lowered: &str) -> bool {
    PASCAL_NOT_ROUTINES.contains(&lowered)
}
