//! The ASCII glyph set.

use super::Glyphs;
use super::PLAIN_COLORS;

/// The fork's `ASCII_GLYPHS`: 7-bit ASCII only, the same keys and spinner frame count as `UNICODE_GLYPHS`.
pub const ASCII_GLYPHS: Glyphs = Glyphs {
    colors: PLAIN_COLORS,
    ok: "[OK]",
    err: "[ERR]",
    info: "[i]",
    warn: "[!]",
    spinner: [".", "*", "+", "x", "o", "O"],
    bar_filled: "#",
    bar_empty: "-",
    rail: "|",
    phase_done: "*",
    dash: "-",
    h_line: "-",
    tree_branch: "|-- ",
    tree_last: "`-- ",
    tree_pipe: "|   ",
};
