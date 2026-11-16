//! A `&str` as the one-byte-per-UTF-16-unit view the fork's regular expressions are matched on.

use ::source_files::js::js_view;

/// `text`'s `js_view`: offsets into it are JavaScript string offsets, and ASCII stays ASCII, so a capture of an
/// ASCII-only class reads back as the text it matched.
pub(crate) fn js_view_of(text: &str) -> Vec<u8> {
    js_view(&text.encode_utf16().collect::<Vec<u16>>())
}
