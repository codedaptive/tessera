//! The Unicode glyph set.

use super::Glyphs;

/// The fork's `UNICODE_GLYPHS`.
pub const UNICODE_GLYPHS: Glyphs = Glyphs {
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
};
