//! The glyph set this process prints with.

use super::{supports_unicode, Glyphs, ASCII_GLYPHS, UNICODE_GLYPHS};
use std::sync::OnceLock;

/// `UNICODE_GLYPHS` or `ASCII_GLYPHS` as `supports_unicode` decides from this process's environment, decided
/// once and kept, so one run never mixes the two sets.
pub fn glyphs_for_terminal() -> &'static Glyphs {
    static CHOSEN: OnceLock<&'static Glyphs> = OnceLock::new();
    CHOSEN.get_or_init(|| {
        let env = |name: &str| std::env::var(name).ok();
        if supports_unicode(&env, cfg!(windows)) {
            &UNICODE_GLYPHS
        } else {
            &ASCII_GLYPHS
        }
    })
}
