//! `unit_at`: JavaScript's `charCodeAt` for the pre-parse.

/// The code unit at `i`, or 0 past either end. JavaScript gives NaN there, which no test of the pre-parse matches;
/// 0 matches none of them either (no character class it reads holds NUL), so an index one before the start can be
/// passed as `i.wrapping_sub(1)`.
pub(crate) fn unit_at(s: &[u16], i: usize) -> u16 {
    s.get(i).copied().unwrap_or(0)
}
