//! `is_js_space`: JavaScript's `\s`, the whitespace the fork's Dart scope reader skips.

/// Whether `c` is whitespace to a JavaScript regex `\s` and to `String.prototype.trim` (fork
/// `dart-local-scope.ts:69-70`, `426`, `434`): the ASCII blanks `\t \n \v \f \r` and space, and the Unicode spaces
/// U+00A0, U+1680, U+2000-U+200A, U+2028, U+2029, U+202F, U+205F, U+3000 and U+FEFF. Rust's `char::is_whitespace`
/// differs (it takes U+0085 and leaves U+FEFF).
pub(super) fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n'
            | '\u{b}'
            | '\u{c}'
            | '\r'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}
