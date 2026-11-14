//! One level of what the lexer is inside (4fdda779 jsx-code.ts:34-40).

use super::mode::Mode;

pub(super) struct Frame {
    pub(super) mode: Mode,
    /// Code: braces opened in this frame and not closed yet.
    pub(super) braces: u32,
    /// Tag and Children: where the element's name is in the source, which its closing tag repeats.
    pub(super) name: (usize, usize),
}
