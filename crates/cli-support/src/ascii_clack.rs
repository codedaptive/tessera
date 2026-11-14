//! clack's fallback symbol set.

use super::ClackSymbols;

/// clack's symbols for a terminal without Unicode (`@clack/prompts` 1.3.0). Not 7-bit ASCII: clack keeps `—`
/// (U+2014) for `bar_end` and `•` (U+2022) for `info`.
pub const ASCII_CLACK: ClackSymbols = ClackSymbols {
    bar_start: "T",
    bar: "|",
    bar_end: "—",
    step_submit: "o",
    info: "•",
    success: "*",
    warn: "!",
    error: "x",
    bar_h: "-",
    corner_top_right: "+",
    connect_left: "+",
    corner_bottom_right: "+",
};
