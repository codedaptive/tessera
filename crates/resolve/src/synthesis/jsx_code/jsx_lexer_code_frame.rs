//! Enter code: a JSX `{…}` or a template's `${…}` (4fdda779 jsx-code.ts:182-186).

use super::frame::Frame;
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;

impl JsxLexer {
    pub(super) fn code_frame(&mut self) {
        self.stack.push(Frame::new(Mode::Code, (0, 0)));
        self.expr_end = false;
        self.after_dot = false;
    }
}
