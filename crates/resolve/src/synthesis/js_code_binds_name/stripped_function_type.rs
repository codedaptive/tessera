//! `StrippedFunction`: what `stripped_function` answers. Named `stripped_function_type.rs` because
//! `stripped_function.rs` holds the function of the same name.

/// A whole function's lines, joined with `\n` and comments blanked, and the byte offset where each of its lines ends
/// in that text.
pub(super) struct StrippedFunction {
    pub(super) code: String,
    pub(super) line_ends: Vec<usize>,
}
