//! The JSX lexer's state for one file (4fdda779 jsx-code.ts:28-56, 137-186). Its steps are in the sibling
//! `jsx_lexer_*` files, one `impl` block each.

use std::collections::BTreeSet;

use super::jsx_chars::at;

/// What the lexer reads: code, a template's text, an element's opening tag (its attributes), or its children.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Code,
    Template,
    Tag,
    Children,
}

pub(super) struct Frame {
    pub(super) mode: Mode,
    /// Code: braces opened in this frame and not closed yet.
    pub(super) braces: u32,
    /// Tag and Children: where the element's name is in the source, which its closing tag repeats.
    pub(super) name: (usize, usize),
}

/// Where an element opened among code: what to undo to read its `<` again.
pub(super) struct Root {
    pub(super) at: usize,
    pub(super) depth: usize,
    pub(super) blanks: usize,
}

/// How many elements may fail to read before the file is read as it is.
pub(super) const MAX_REREADS: u32 = 64;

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

impl JsxLexer {
    pub(super) fn new(src: &str) -> Self {
        let src: Vec<char> = src.chars().collect();
        JsxLexer {
            n: src.len(),
            src,
            blanks: Vec::new(),
            stack: vec![frame(Mode::Code, (0, 0))],
            roots: Vec::new(),
            operators: BTreeSet::new(),
            i: 0,
            expr_end: false,
            after_dot: false,
            rereads: 0,
        }
    }

    pub(super) fn c(&self, k: usize) -> u32 {
        at(&self.src, k)
    }

    pub(super) fn blank(&mut self, from: usize, to: usize) {
        if to > from {
            self.blanks.push(from);
            self.blanks.push(to.min(self.n));
        }
    }

    pub(super) fn code_frame(&mut self) {
        self.stack.push(frame(Mode::Code, (0, 0)));
        self.expr_end = false;
        self.after_dot = false;
    }

    /// The innermost frame. The stack always holds the file's own code frame below whatever opened on it.
    pub(super) fn top(&mut self) -> &mut Frame {
        let last = self.stack.len() - 1;
        &mut self.stack[last]
    }

    /// An expression just ended (`)`, a string, a closed element): a `<` then compares, a `/` divides.
    pub(super) fn ends_expression(&mut self, next: usize) {
        self.i = next;
        self.expr_end = true;
        self.after_dot = false;
    }

    /// An operator or opener: an expression can start after it.
    pub(super) fn starts_expression(&mut self, next: usize) {
        self.i = next;
        self.expr_end = false;
        self.after_dot = false;
    }
}

pub(super) fn frame(mode: Mode, name: (usize, usize)) -> Frame {
    Frame {
        mode,
        braces: 0,
        name,
    }
}
