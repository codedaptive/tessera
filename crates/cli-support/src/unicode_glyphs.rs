//! The Unicode glyph set.

use super::Glyphs;
use super::PLAIN_COLORS;
use super::UNICODE_CLACK;

/// The fork's `UNICODE_GLYPHS`, with clack's Unicode symbols.
pub const UNICODE_GLYPHS: Glyphs = Glyphs {
    colors: PLAIN_COLORS,
    ok: "✓",
    err: "✗",
    info: "ℹ",
    warn: "⚠",
    spinner: ["·", "✢", "✳", "✶", "✻", "✽"],
    bar_filled: "█",
    bar_empty: "░",
    rail: "│",
    phase_done: "◆",
    dash: "—",
    h_line: "─",
    tree_branch: "├── ",
    tree_last: "└── ",
    tree_pipe: "│   ",
    clack: UNICODE_CLACK,
};
