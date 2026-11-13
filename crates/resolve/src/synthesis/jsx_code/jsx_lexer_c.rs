//! The lexer's char at an index (4fdda779 jsx-code.ts:164, `this.src.charCodeAt`).

use super::at::at;
use super::jsx_lexer::JsxLexer;

impl JsxLexer {
    pub(super) fn c(&self, k: usize) -> u32 {
        at(&self.src, k)
    }
}
