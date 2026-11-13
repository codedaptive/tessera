//! clack's Unicode symbol set.

use super::ClackSymbols;

/// clack's Unicode symbols (`@clack/prompts` 1.3.0).
pub const UNICODE_CLACK: ClackSymbols = ClackSymbols {
    bar_start: "┌",
    bar: "│",
    bar_end: "└",
    step_submit: "◇",
    info: "●",
    success: "◆",
    warn: "▲",
    error: "■",
    bar_h: "─",
    corner_top_right: "╮",
    connect_left: "├",
    corner_bottom_right: "╯",
};
