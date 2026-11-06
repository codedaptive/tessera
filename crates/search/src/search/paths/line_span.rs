//! `line_span`: the fork's `lineSpan` (query-paths.ts).

/// Nothing real is this long; a larger number is a port, an id or a year typo.
const MAX_LINE_NUMBER: u64 = 1_000_000;

/// The 1-based line span from digit strings `a` and `b` (`b` absent: one line), ends ordered, or None when either
/// is 0 or over a million.
pub(super) fn line_span(a: &str, b: Option<&str>) -> Option<(u32, u32)> {
    let start = line_number(a)?;
    let end = match b {
        Some(b) => line_number(b)?,
        None => start,
    };
    Some((start.min(end), start.max(end)))
}

/// A digit string as a line number in 1..=1_000_000 (a number too long for u64 is over the cap anyway).
fn line_number(digits: &str) -> Option<u32> {
    let n: u64 = digits.parse().ok()?;
    if n < 1 || n > MAX_LINE_NUMBER {
        return None;
    }
    u32::try_from(n).ok()
}
