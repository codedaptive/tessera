//! `is_scan_blank`: the brace scanner's `isBlank`.

/// Whether `c` is a blank the brace scanner steps over on a line: space, tab, `\r`, form feed or vertical tab (a
/// newline is read apart, as it ends a directive; the non-ASCII spaces count as identifier units there).
pub(crate) fn is_scan_blank(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | 0x0B | 0x0C)
}
