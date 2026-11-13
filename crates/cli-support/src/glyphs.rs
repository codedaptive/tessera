//! The glyph set of the command line's output.

use super::ClackSymbols;
use super::Colors;

/// The symbols the command line prints. The glyph keys are one of two sets: `UNICODE_GLYPHS`, or `ASCII_GLYPHS` for
/// a terminal not known to show UTF-8 (`supports_unicode`). The fork's `Glyphs`, every key kept, plus `clack`, which
/// is chosen apart (`clack_symbols_for`), as its field doc says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glyphs {
    /// Palette used by printers; `glyphs_for_terminal` chooses it once for process output.
    pub colors: Colors,
    pub ok: &'static str,
    pub err: &'static str,
    pub info: &'static str,
    pub warn: &'static str,
    pub spinner: [&'static str; 6],
    pub bar_filled: &'static str,
    pub bar_empty: &'static str,
    pub rail: &'static str,
    pub phase_done: &'static str,
    pub dash: &'static str,
    pub h_line: &'static str,
    pub tree_branch: &'static str,
    pub tree_last: &'static str,
    pub tree_pipe: &'static str,
    /// clack's symbol set for the `clack_*` printers, chosen apart from the glyphs above: clack decides with
    /// `is-unicode-supported`, which reads neither `CODEGRAPH_ASCII` nor `CODEGRAPH_UNICODE`.
    pub clack: ClackSymbols,
}
