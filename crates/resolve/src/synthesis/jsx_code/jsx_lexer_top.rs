//! The innermost frame (4fdda779 jsx-code.ts:163).

use super::frame::Frame;
use super::jsx_lexer::JsxLexer;

impl JsxLexer {
    /// The stack always holds the file's own code frame below whatever opened on it.
    pub(super) fn top(&mut self) -> &mut Frame {
        let last = self.stack.len() - 1;
        &mut self.stack[last]
    }
}
