//! `truncate_output`: the fork's cap on a tool answer's length.

/// The most UTF-16 code units an answer keeps (the fork's `MAX_OUTPUT_LENGTH`, counted as JavaScript's `length`).
const MAX_OUTPUT_LENGTH: usize = 15_000;

/// The fork's `truncateOutput`: text of at most `MAX_OUTPUT_LENGTH` UTF-16 units is returned as it is; longer text
/// is cut at its last newline within the limit when that newline is past 80% of it (else at the limit itself) and
/// ends with "\n\n... (output truncated)". The cut counts UTF-16 units as the fork does; one that would split a
/// character outside the BMP keeps the character whole, where JavaScript would keep half of it.
pub fn truncate_output(text: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= MAX_OUTPUT_LENGTH {
        return text.to_string();
    }
    let window = &units[..MAX_OUTPUT_LENGTH];
    let newline = window.iter().rposition(|&u| u == u16::from(b'\n'));
    let cut = match newline {
        Some(at) if at * 5 > MAX_OUTPUT_LENGTH * 4 => at,
        _ => MAX_OUTPUT_LENGTH,
    };
    let cut = if (0xDC00..0xE000).contains(&units[cut]) {
        cut + 1
    } else {
        cut
    };
    let mut out = String::from_utf16_lossy(&units[..cut]);
    out.push_str("\n\n... (output truncated)");
    out
}
