//! The lexer's loop and its way back from an element that failed to read (4fdda779 jsx-code.ts:157-204).

use super::blank_ranges::blank_ranges;
use super::jsx_lexer::{JsxLexer, Mode, MAX_REREADS};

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

    /// Undo back to the innermost element still open among code and read its `<` again as an operator. False when
    /// there is none, or too many have failed: the file is then read as it is.
    pub(super) fn reread(&mut self) -> bool {
        let Some(root) = self.roots.pop() else {
            return false;
        };
        self.rereads += 1;
        if self.rereads > MAX_REREADS {
            return false;
        }
        self.stack.truncate(root.depth);
        self.blanks.truncate(root.blanks);
        self.operators.retain(|&k| k <= root.at);
        self.operators.insert(root.at);
        self.i = root.at;
        self.expr_end = false;
        self.after_dot = false;
        true
    }
}
