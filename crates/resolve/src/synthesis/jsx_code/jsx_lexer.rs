//! The JSX lexer's state for one file (4fdda779 jsx-code.ts:131-155). Its methods are in the sibling `jsx_lexer_*`
//! files, one `impl` block each.

use std::collections::BTreeSet;

use super::frame::Frame;
use super::root::Root;

pub(super) struct JsxLexer {
    pub(super) src: Vec<char>,
    pub(super) n: usize,
    /// Ranges to blank, as start and end pairs, in source order.
    pub(super) blanks: Vec<usize>,
    pub(super) stack: Vec<Frame>,
    /// The elements opened among code that are still open, innermost last.
    pub(super) roots: Vec<Root>,
    /// `<`s that failed to read as an element.
    pub(super) operators: BTreeSet<usize>,
    pub(super) i: usize,
    /// Whether the last token ends an expression: a `<` then compares, a `/` divides.
    pub(super) expr_end: bool,
    /// Whether the last token is a `.`, so a keyword is a property's name.
    pub(super) after_dot: bool,
    pub(super) rereads: u32,
}
