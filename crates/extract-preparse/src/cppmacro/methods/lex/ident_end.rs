//! `ident_end`: the macro-method pass's `wordEnd`.

use ::source_files::js::is_word;

/// The end of the ASCII identifier (`[A-Za-z_]\w*`) starting at `at` in `view`, or None when none starts there.
pub(crate) fn ident_end(view: &[u8], at: usize) -> Option<usize> {
    let first = *view.get(at)?;
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return None;
    }
    Some(at + 1 + view[at + 1..].iter().take_while(|&&b| is_word(b)).count())
}
