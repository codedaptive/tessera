//! The lexer's loop (4fdda779 jsx-code.ts:157-176).

use super::blank_ranges::blank_ranges;
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;

impl JsxLexer {
    /// The source with comments, string, template and regex contents and JSX attribute strings blanked; `None`
    /// when the file does not read as one program (jsx-code.ts:21-25).
    pub(super) fn read(mut self) -> Option<String> {
        // The fork's bound on steps, so a file that rereads without end is given up.
        let budget = 4 * self.n + 65536;
        let mut steps = 0;
        loop {
            while self.i < self.n {
                steps += 1;
                if steps > budget {
                    return None;
                }
                let c = self.c(self.i);
                let ok = match self.top().mode {
                    Mode::Code => self.code(c),
                    Mode::Template => self.template(c),
                    Mode::Tag => self.tag(c),
                    Mode::Children => self.children(c),
                };
                if !ok {
                    return None;
                }
            }
            if self.stack.len() == 1 && self.stack[0].braces == 0 {
                break;
            }
            if !self.reread() {
                return None;
            }
        }
        Some(blank_ranges(&self.src, &self.blanks))
    }
}
