//! JavaScript's `\s` on one character, from the same table `js_view` reads a UTF-16 unit with.

use ::source_files::js::{is_js_space, js_view};

/// Whether JavaScript's `\s` (and `trim`) counts `c` as whitespace. A character outside the BMP never is.
pub(crate) fn is_js_space_char(c: char) -> bool {
    let mut units = [0u16; 2];
    match c.encode_utf16(&mut units) {
        [unit] => js_view(&[*unit]).first().is_some_and(|&byte| is_js_space(byte)),
        _ => false,
    }
}
