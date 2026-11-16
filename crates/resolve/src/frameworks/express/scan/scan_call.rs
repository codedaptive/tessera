//! One call's extent and its text with string and regex bodies blanked (fork 4fdda779
//! src/resolution/frameworks/express.ts:371-419).

use super::closes_on_line::closes_on_line;
use super::regex_literal_end_at::regex_literal_end_at;

/// A call scanned from its `(`: the byte offset of its matching `)`, and `safe[open..=close]` with every byte of a
/// string's contents and a regex literal's body replaced by a space (a `\n` kept), so offsets into it are offsets
/// into `safe`.
pub(in crate::frameworks::express) struct ScanCall {
    pub(in crate::frameworks::express) close: usize,
    pub(in crate::frameworks::express) structure: String,
}

/// The call whose `(` is at `open`, scanned to its matching `)`, or `None` when it never closes. Blanking means
/// `/[^]]/`, `/}/`, `'a, b)'` or a backtick inside a regex cannot end an argument or a body early. A `'` or `"` with
/// no closing quote on its line is JSX text (`<p>Don't</p>`), kept as is; a `'` or `"` string stops at a newline,
/// a template literal does not. Scanned from the call's own paren, so nothing earlier in the file can throw it off.
pub(in crate::frameworks::express) fn scan_call(safe: &str, open: usize) -> Option<ScanCall> {
    let b = safe.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0isize;
    let mut i = open;
    while i < b.len() {
        let c = b[i];
        if matches!(c, b'"' | b'\'') && !closes_on_line(safe, i) {
            out.push(c);
        } else if matches!(c, b'"' | b'\'' | b'`') {
            i = blank_string(b, i, &mut out);
        } else if let Some(end) = regex_end(safe, i) {
            out.push(b'/');
            out.resize(out.len() + (end - i - 1), b' ');
            out.push(b'/');
            i = end;
        } else {
            out.push(c);
            depth += match c {
                b'(' => 1,
                b')' => -1,
                _ => 0,
            };
            if c == b')' && depth == 0 {
                return Some(ScanCall { close: i, structure: String::from_utf8(out).ok()? });
            }
        }
        i += 1;
    }
    None
}

/// Copies the string opened by the quote at `i` into `out` with its contents blanked byte for byte, and returns the
/// offset of its closing quote (or of the `\n` that ends a `'`/`"` string, or the end of the text) (express.ts:390-401).
fn blank_string(b: &[u8], mut i: usize, out: &mut Vec<u8>) -> usize {
    let q = b[i];
    out.push(q);
    i += 1;
    while i < b.len() && b[i] != q {
        if q != b'`' && b[i] == b'\n' {
            break;
        }
        if b[i] == b'\\' && i + 1 < b.len() {
            out.push(b' ');
            i += 1;
        }
        out.push(if b[i] == b'\n' { b'\n' } else { b' ' });
        i += 1;
    }
    if let Some(&close) = b.get(i) {
        out.push(close);
    }
    i
}

/// The close of the regex literal a `/` at `i` opens; a `//` or `/*` opens none (express.ts:403-410).
fn regex_end(safe: &str, i: usize) -> Option<usize> {
    let b = safe.as_bytes();
    if b[i] != b'/' || matches!(b.get(i + 1), Some(b'/' | b'*')) {
        return None;
    }
    regex_literal_end_at(safe, i)
}
