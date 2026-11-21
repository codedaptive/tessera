//! `truncate_output_leaving`: the fork's cap on a tool answer's length, with room kept for text appended after the
//! cut.

/// The most UTF-16 code units an answer keeps (the fork's `MAX_OUTPUT_LENGTH`, counted as JavaScript's `length`).
const MAX_OUTPUT_LENGTH: usize = 15_000;

/// The fork's `truncateOutput` with the cap lowered by `reserve` (to `MAX_OUTPUT_LENGTH - reserve`, at least 0), so
/// text of `reserve` units appended afterwards stays within `MAX_OUTPUT_LENGTH` (for a `reserve` of at most
/// `MAX_OUTPUT_LENGTH`; above it the cap is 0 and the output is the marker plus the reserved text), plus the 24-unit
/// truncation marker when the text was cut (and one unit more when the cut keeps a surrogate pair whole). Text of at
/// most the lowered cap in UTF-16 units is returned as it is; longer text is cut at its last newline within the cap
/// when that newline is past 80% of it (else at the cap itself) and ends with "\n\n... (output truncated)". The cut
/// counts UTF-16 units as the fork does; one that would split a character outside the BMP keeps the character whole,
/// where JavaScript would keep half of it.
pub fn truncate_output_leaving(text: &str, reserve: usize) -> String {
    let cap = MAX_OUTPUT_LENGTH.saturating_sub(reserve);
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= cap {
        return text.to_string();
    }
    let newline = units[..cap].iter().rposition(|&u| u == u16::from(b'\n'));
    let cut = match newline {
        Some(at) if at * 5 > cap * 4 => at,
        _ => cap,
    };
    // `cut` is at most `cap`, which is below `units.len()` here, so `units[cut]` exists.
    let cut = if (0xDC00..0xE000).contains(&units[cut]) {
        cut + 1
    } else {
        cut
    };
    let mut out = String::from_utf16_lossy(&units[..cut]);
    out.push_str("\n\n... (output truncated)");
    out
}
