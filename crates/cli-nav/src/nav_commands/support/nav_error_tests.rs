//! The fork's `error()`: the error glyph, a space and the message, on stderr; the command then exits 1.

use super::nav_error;
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::UNICODE_GLYPHS;

#[test]
fn the_message_follows_the_error_glyph_on_one_line_and_the_status_is_one() {
    for glyphs in [&UNICODE_GLYPHS, &ASCII_GLYPHS] {
        let mut err = Vec::new();
        assert_eq!(nav_error(glyphs, &mut err, "callers failed: disk gone"), 1);
        assert_eq!(String::from_utf8(err).unwrap(), format!("{} callers failed: disk gone\n", glyphs.err));
    }
}
