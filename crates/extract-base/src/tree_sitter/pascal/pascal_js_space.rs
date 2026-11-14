//! JavaScript's regex `\s` as a character class, for the Pascal text patterns the fork writes with `\s`.

/// `\s` in a JavaScript regex: the WhiteSpace and LineTerminator characters, with U+FEFF and without U+0085 (Rust's
/// `\s` is the other way round for both).
pub(crate) const PASCAL_JS_SPACE: &str =
    r"[\t\n\x0B\x0C\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]";
