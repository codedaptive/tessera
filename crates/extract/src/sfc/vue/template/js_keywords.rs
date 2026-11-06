//! `JS_KEYWORDS`: the fork's `KEYWORDS` (`src/extraction/vue-template-calls.ts`).

/// Words that can stand before `(` without being a call.
pub(crate) const JS_KEYWORDS: [&str; 40] = [
    "if", "else", "for", "while", "do", "switch", "case", "default", "break", "continue", "return", "throw", "try",
    "catch", "finally", "function", "class", "new", "delete", "typeof", "void", "instanceof", "in", "of", "var",
    "let", "const", "this", "super", "import", "export", "await", "async", "yield", "with", "debugger", "true",
    "false", "null", "undefined",
];
