//! An expression just ended (4fdda779 jsx-code.ts:294-296, 368-370, 398-400).

use super::jsx_lexer::JsxLexer;

impl JsxLexer {
    /// After a `)`, a string or a closed template, a `<` compares and a `/` divides.
    pub(super) fn ends_expression(&mut self, next: usize) {
        self.i = next;
        self.expr_end = true;
        self.after_dot = false;
    }
}
