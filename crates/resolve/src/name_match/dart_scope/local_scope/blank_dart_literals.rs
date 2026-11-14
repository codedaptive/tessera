//! `blank_dart_literals`: the source with its comments and string text blanked.

use super::is_js_space::is_js_space;
use super::is_word_char::is_word_char;

/// The source with comments and the text of string literals blanked to spaces, byte by byte, offsets and newlines
/// (`\n`, `\r`) kept (fork `blankDartLiterals`, `dart-local-scope.ts:534-630`). Code inside a `${…}` interpolation
/// stays, minus the braces that delimit it; block comments nest; raw strings (`r'…'`) have no escapes or
/// interpolation; a string with one quote character (not a triple) ends at its line's end however it was left. The
/// fork counts in UTF-16 units and keeps non-ASCII text outside literals; here a non-ASCII blank outside them (a
/// byte-order mark) is blanked to spaces too, so the byte-wise ASCII `\s` of the readers after this sees what the
/// fork's Unicode `\s` sees. Dart identifiers are ASCII, so every other non-ASCII byte is in a literal or a comment.
pub(super) fn blank_dart_literals(source: &str) -> Vec<u8> {
    let mut lexer = Lexer { source, out: source.as_bytes().to_vec(), quote: None, raw: false, suspended: Vec::new() };
    let mut i = 0;
    while i < source.len() {
        i = match lexer.quote {
            Some(quote) => lexer.in_string(i, quote),
            None => lexer.in_code(i),
        };
    }
    lexer.out
}

/// The scan's state: the string being read (its quote), whether it is raw, and the strings an interpolation was
/// opened from, innermost last, each with the brace depth inside its interpolation.
struct Lexer<'a> {
    source: &'a str,
    out: Vec<u8>,
    quote: Option<&'static [u8]>,
    raw: bool,
    suspended: Vec<(&'static [u8], usize)>,
}

impl Lexer<'_> {
    fn blank(&mut self, from: usize, to: usize) {
        for k in from..to.min(self.out.len()) {
            if !matches!(self.out[k], b'\n' | b'\r') {
                self.out[k] = b' ';
            }
        }
    }

    /// One step inside a string at `i`; the offset to read next (`:554-582`).
    fn in_string(&mut self, i: usize, quote: &'static [u8]) -> usize {
        let src = self.source.as_bytes();
        if src[i..].starts_with(quote) {
            self.quote = None;
            return i + quote.len();
        }
        if !self.raw && src[i] == b'\\' {
            self.blank(i, i + 2);
            return i + 2;
        }
        if !self.raw && src[i] == b'$' && src.get(i + 1) == Some(&b'{') {
            self.blank(i, i + 2);
            self.suspended.push((quote, 0));
            self.quote = None;
            return i + 2;
        }
        if quote.len() != 1 || src[i] != b'\n' {
            self.blank(i, i + 1);
        } else {
            self.quote = None;
        }
        i + 1
    }

    /// One step in code at `i`; the offset to read next (`:583-627`).
    fn in_code(&mut self, i: usize) -> usize {
        let src = self.source.as_bytes();
        match (src[i], src.get(i + 1)) {
            (b'/', Some(b'/')) => {
                let end = src[i..].iter().position(|&c| c == b'\n').map_or(src.len(), |p| i + p);
                self.blank(i, end);
                end
            }
            (b'/', Some(b'*')) => {
                let end = block_comment_end(src, i);
                self.blank(i, end);
                end
            }
            (b'{' | b'}', _) if !self.suspended.is_empty() => {
                self.interpolation_brace(i);
                i + 1
            }
            (b'"' | b'\'', _) => {
                let ch = src[i];
                self.raw = i.checked_sub(1).is_some_and(|p| src[p] == b'r')
                    && !i.checked_sub(2).is_some_and(|p| is_word_char(src[p]));
                let triple = src.get(i + 1) == Some(&ch) && src.get(i + 2) == Some(&ch);
                let quote: &'static [u8] = match (ch, triple) {
                    (b'"', true) => b"\"\"\"",
                    (b'"', false) => b"\"",
                    (_, true) => b"'''",
                    (_, false) => b"'",
                };
                self.quote = Some(quote);
                i + quote.len()
            }
            _ => {
                let blank = self.source.get(i..).and_then(|rest| rest.chars().next()).filter(|&c| !c.is_ascii() && is_js_space(c));
                if let Some(c) = blank {
                    self.blank(i, i + c.len_utf8());
                }
                i + 1
            }
        }
    }

    /// A brace in an interpolation's code: one it opens, one it closes, or the `}` that ends it and resumes its string.
    fn interpolation_brace(&mut self, i: usize) {
        let opens = self.source.as_bytes()[i] == b'{';
        let Some(top) = self.suspended.last_mut() else {
            return;
        };
        if opens {
            top.1 += 1;
        } else if top.1 > 0 {
            top.1 -= 1;
        } else {
            let quote = top.0;
            self.suspended.pop();
            self.blank(i, i + 1);
            self.quote = Some(quote);
            self.raw = false;
        }
    }
}

/// The end of the block comment opened at `from`, nested ones included, or the end of the source (`:590-606`).
fn block_comment_end(src: &[u8], from: usize) -> usize {
    let mut depth = 1;
    let mut j = from + 2;
    while j < src.len() && depth > 0 {
        match (src[j], src.get(j + 1)) {
            (b'/', Some(b'*')) => {
                depth += 1;
                j += 2;
            }
            (b'*', Some(b'/')) => {
                depth -= 1;
                j += 2;
            }
            _ => j += 1,
        }
    }
    j
}
