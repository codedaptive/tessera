//! `quoted_end`: the brace scanner's `quotedEnd`.

/// Past the string or character literal whose quote is at `quote` in `view`: past its closing quote, or at the
/// newline that ends it unclosed (a `\` escapes the next unit, or a `\r\n` pair); the text's length when it runs
/// out.
pub(crate) fn quoted_end(view: &[u8], quote: usize) -> usize {
    let q = view[quote];
    let mut j = quote + 1;
    while j < view.len() {
        let c = view[j];
        if c == b'\\' {
            j += if view.get(j + 1) == Some(&b'\r') && view.get(j + 2) == Some(&b'\n') { 3 } else { 2 };
        } else if c == q {
            return j + 1;
        } else if c == b'\n' {
            return j;
        } else {
            j += 1;
        }
    }
    view.len()
}
