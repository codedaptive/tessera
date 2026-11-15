//! `Lexer::blank`.

use super::lexer::Lexer;

impl Lexer<'_> {
    pub(super) fn blank(&mut self, from: usize, to: usize) {
        for k in from..to.min(self.out.len()) {
            if !matches!(self.out[k], b'\n' | b'\r') {
                self.out[k] = b' ';
            }
        }
    }
}
