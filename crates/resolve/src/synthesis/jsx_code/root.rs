//! An element opened among code (4fdda779 jsx-code.ts:42-47).

/// Where an element opened among code: what to undo to read its `<` again.
pub(super) struct Root {
    pub(super) at: usize,
    pub(super) depth: usize,
    pub(super) blanks: usize,
}
