//! `literal_close`: the macro-method pass's `quotedEnd`.

/// Past the string or character literal whose quote is at `quote` in `view`: past its closing quote, or past the
/// newline that ends it unclosed (a `\` skips the unit after it); the text's length at the latest.
pub(crate) fn literal_close(view: &[u8], quote: usize) -> usize {
    let q = view[quote];
    let mut j = quote + 1;
    while j < view.len() && view[j] != q && view[j] != b'\n' {
        j += if view[j] == b'\\' { 2 } else { 1 };
    }
    view.len().min(j + 1)
}
