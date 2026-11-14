//! `holds_block`: pascal-preparse.ts:554-574.

use super::comment_or_string_end::comment_or_string_end;
use super::is_ident_start::is_ident_start;
use super::lower_slice::lower_slice;
use super::word_end::word_end;

/// Whether the code from `from` to `to` holds a `begin` or an `asm` outside strings and comments: a body, or a part of
/// one.
pub(crate) fn holds_block(s: &[u16], from: usize, to: usize) -> bool {
    let mut i = from;
    while i < to {
        if let Some(k) = comment_or_string_end(s, i) {
            i = k;
            continue;
        }
        if !is_ident_start(s[i]) {
            i += 1;
            continue;
        }
        let e = word_end(s, i + 1);
        if (e - i == 3 || e - i == 5) && matches!(lower_slice(s, i, e).as_str(), "begin" | "asm") {
            return true;
        }
        i = e;
    }
    false
}
