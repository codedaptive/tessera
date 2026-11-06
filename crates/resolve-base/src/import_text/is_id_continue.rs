//! `is_id_continue`: can this character continue a JavaScript identifier?

use std::sync::OnceLock;

use regex::Regex;

/// `$`, `_`, a zero-width (non-)joiner or a Unicode `ID_Continue` character: what `[$‌‍\p{ID_Continue}]`
/// accepts.
pub(super) fn is_id_continue(c: char) -> bool {
    static ID_CONTINUE: OnceLock<Regex> = OnceLock::new();
    if matches!(c, '$' | '_' | '\u{200c}' | '\u{200d}') {
        return true;
    }
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    ID_CONTINUE
        .get_or_init(|| Regex::new(r"^\p{ID_Continue}$").expect("static pattern"))
        .is_match(c.encode_utf8(&mut [0; 4]))
}
