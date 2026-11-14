//! The char at an index as a code point (4fdda779 jsx-code.ts:164, the lexer's `charCodeAt`).

use super::none::NONE;

/// The char at `k` as a code point, `NONE` past the end.
pub(super) fn at(src: &[char], k: usize) -> u32 {
    src.get(k).map_or(NONE, |&c| u32::from(c))
}
