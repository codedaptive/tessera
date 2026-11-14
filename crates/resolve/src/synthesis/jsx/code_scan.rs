//! Byte-level reading of a span's code for the destructuring and parameter checks (4fdda779
//! callback-synthesizer.ts:2363-2366, 2518-2553). Positions are byte offsets that may run to -1 as the fork's do;
//! every bracket, quote and identifier char they compare is ASCII, so a byte answers what the fork's char does.
//! Space is ASCII whitespace here: a non-ASCII space between brackets (the fork's `\s` reads it) ends a walk.

/// How far a bracket walk reads: no pattern or parameter list runs longer (4fdda779 callback-synthesizer.ts:2366).
const PATTERN_REACH: isize = 10_000;

/// A byte offset as a position; a `str` is never longer than `isize::MAX`.
pub(super) fn pos(at: usize) -> isize {
    isize::try_from(at).unwrap_or(isize::MAX)
}

/// The byte at `at`; `None` past either end.
pub(super) fn byte_at(code: &str, at: isize) -> Option<u8> {
    usize::try_from(at)
        .ok()
        .and_then(|i| code.as_bytes().get(i).copied())
}

/// `[\w$]` (4fdda779 callback-synthesizer.ts:2363).
pub(super) fn is_id_char(b: Option<u8>) -> bool {
    b.is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$')
}

/// Past the spaces at `at`, walking by `step` (4fdda779 callback-synthesizer.ts:2550-2553).
pub(super) fn skip_space(code: &str, mut at: isize, step: isize) -> isize {
    while matches!(byte_at(code, at), Some(b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)) {
        at += step;
    }
    at
}

/// The identifier that ends at `end` (4fdda779 callback-synthesizer.ts:2544-2548).
pub(super) fn word_ending_at(code: &str, end: isize) -> &str {
    let mut start = end;
    while start > 0 && is_id_char(byte_at(code, start - 1)) {
        start -= 1;
    }
    match (usize::try_from(start), usize::try_from(end + 1)) {
        (Ok(start), Ok(end)) => code.get(start..end).unwrap_or(""),
        _ => "",
    }
}

/// The `(`, `[` or `{` around `from`, past balanced brackets; -1 when none is near (4fdda779
/// callback-synthesizer.ts:2519-2530).
pub(super) fn enclosing_opener(code: &str, from: isize) -> isize {
    let mut depth = 0;
    let mut i = from;
    while i >= 0.max(from - PATTERN_REACH) {
        match byte_at(code, i) {
            Some(b')' | b']' | b'}') => depth += 1,
            Some(b'(' | b'[' | b'{') if depth == 0 => return i,
            Some(b'(' | b'[' | b'{') => depth -= 1,
            _ => {}
        }
        i -= 1;
    }
    -1
}

/// The bracket that closes the one at `open`; -1 when none is near (4fdda779 callback-synthesizer.ts:2533-2541).
pub(super) fn matching_closer(code: &str, open: isize) -> isize {
    let mut depth = 0;
    let stop = pos(code.len()).min(open + PATTERN_REACH);
    let mut i = open;
    while i < stop {
        match byte_at(code, i) {
            Some(b'(' | b'[' | b'{') => depth += 1,
            Some(b')' | b']' | b'}') => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
        i += 1;
    }
    -1
}
