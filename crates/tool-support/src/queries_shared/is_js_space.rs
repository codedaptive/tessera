//! `is_js_space`: JavaScript's whitespace, as the fork's `String.prototype.trim` reads it.

/// True for a character in JavaScript's WhiteSpace or LineTerminator sets, the ones `trim` removes: tab, line feed,
/// vertical tab, form feed, carriage return, space, U+00A0, U+1680, U+2000-U+200A, U+2028, U+2029, U+202F, U+205F,
/// U+3000 and U+FEFF. Rust's `char::is_whitespace` differs on two: it leaves out U+FEFF and counts U+0085, which
/// JavaScript does not.
pub fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\u{9}'..='\u{d}'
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
