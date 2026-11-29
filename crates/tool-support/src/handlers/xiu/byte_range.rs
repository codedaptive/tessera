//! `byte_range`: the UTF-8 byte span of a stored line and column range.

/// The UTF-8 byte offsets in `text` of a start and an end position given as the index stores them: lines 1-indexed,
/// columns 0-indexed in UTF-16 code units (as the kernel's `col16` emits), lines split at `\n` only (as the kernel's
/// `line_starts`). Line 0 reads as line 1; a line past the last gives `text.len()`; a column past the line's end
/// clamps to the end of its content, before its `\n`.
pub fn byte_range(
    text: &str,
    start_line: u32,
    start_col_utf16: u32,
    end_line: u32,
    end_col_utf16: u32,
) -> (usize, usize) {
    (
        offset(text, start_line, start_col_utf16),
        offset(text, end_line, end_col_utf16),
    )
}

/// The start of line `line` plus the bytes of its leading chars whose UTF-16 total does not exceed `col`, so a column
/// inside a surrogate pair rounds down and no char is split.
fn offset(text: &str, line: u32, col: u32) -> usize {
    let Some(start) = line_start(text, line.max(1)) else {
        return text.len();
    };
    let end = text[start..]
        .find('\n')
        .map_or(text.len(), |index| start + index);
    let mut units = 0;
    let mut bytes = 0;
    for ch in text[start..end].chars() {
        units += ch.len_utf16();
        if units > col as usize {
            break;
        }
        bytes += ch.len_utf8();
    }
    start + bytes
}

/// The byte where 1-indexed line `line` starts, or None past the last line.
fn line_start(text: &str, line: u32) -> Option<usize> {
    if line == 1 {
        return Some(0);
    }
    text.match_indices('\n')
        .nth(line as usize - 2)
        .map(|(index, _)| index + 1)
}
