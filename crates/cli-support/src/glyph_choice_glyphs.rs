//! `GlyphChoice::glyphs`.

use super::{GlyphChoice, Glyphs, ANSI_COLORS, ASCII_CLACK, ASCII_GLYPHS, PLAIN_COLORS, UNICODE_CLACK, UNICODE_GLYPHS};

impl GlyphChoice {
    /// The glyph set these choices make, as `glyphs_for_terminal` builds it from the same choices.
    pub fn glyphs(&self) -> Glyphs {
        let base = if self.unicode { UNICODE_GLYPHS } else { ASCII_GLYPHS };
        Glyphs {
            colors: if self.colors { ANSI_COLORS } else { PLAIN_COLORS },
            clack: if self.clack_unicode { UNICODE_CLACK } else { ASCII_CLACK },
            ..base
        }
    }
}
