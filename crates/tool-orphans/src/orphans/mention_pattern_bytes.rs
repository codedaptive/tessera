//! `mention_pattern_bytes`: the byte budget of one text-mention pattern on this platform (fork orphans.ts
//! `mentionPatternBytes`). Its answer outside Windows, `MENTION_PATTERN_BYTES`, is in mention_pattern_bytes_const.rs.

use super::mention_pattern_bytes_const::MENTION_PATTERN_BYTES;

/// Windows limits the whole command line to 32,767 UTF-16 units, beside an 8 KiB path batch and the other arguments.
/// UTF-8 bytes are at least the UTF-16 units of the same text, so this byte budget bounds the pattern's share.
const MENTION_PATTERN_BYTES_WINDOWS: usize = 16 * 1024;

/// The byte budget for one mention pattern on this platform: 16 KiB on Windows, `MENTION_PATTERN_BYTES` elsewhere.
pub fn mention_pattern_bytes() -> usize {
    if cfg!(windows) {
        MENTION_PATTERN_BYTES_WINDOWS
    } else {
        MENTION_PATTERN_BYTES
    }
}
