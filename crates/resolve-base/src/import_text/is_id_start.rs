//! `is_id_start`: can this character start a JavaScript identifier?

use std::sync::OnceLock;

use regex::Regex;

/// `$`, `_` or a Unicode `ID_Start` character: what the fork's `[$_\p{ID_Start}]` accepts.
pub(super) fn is_id_start(c: char) -> bool {
    static ID_START: OnceLock<Regex> = OnceLock::new();
    if c == '$' || c == '_' {
        return true;
    }
    if c.is_ascii() {
        return c.is_ascii_alphabetic();
    }
    ID_START
        .get_or_init(|| Regex::new(r"^\p{ID_Start}$").expect("static pattern"))
        .is_match(c.encode_utf8(&mut [0; 4]))
}
