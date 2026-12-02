//! `vb_code`: a VB.NET line's code, without its comment and with its string literals emptied.

/// A VB.NET line's code (fork `vbCode`, vbnet-receivers.ts:176-198): the line up to its comment (a `'`, `‘` or `’`
/// outside a string literal) or a `\r`, each string literal written as `""`. A doubled quote inside a literal is part
/// of it; an unclosed literal runs to the end of the line.
pub(crate) fn vb_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                while let Some(c) = chars.next() {
                    if c != '"' {
                        continue;
                    }
                    if chars.peek() != Some(&'"') {
                        break;
                    }
                    chars.next();
                }
                out.push_str("\"\"");
            }
            '\'' | '\u{2018}' | '\u{2019}' | '\r' => break,
            _ => out.push(ch),
        }
    }
    out
}
