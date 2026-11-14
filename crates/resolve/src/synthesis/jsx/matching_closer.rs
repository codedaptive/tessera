//! `matching_closer`: the bracket that closes another (4fdda779 callback-synthesizer.ts:2532-2541).

use super::byte_at::byte_at;
use super::pattern_reach::PATTERN_REACH;
use super::pos::pos;

/// The bracket that closes the one at `open`; -1 when none is within `PATTERN_REACH`.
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
