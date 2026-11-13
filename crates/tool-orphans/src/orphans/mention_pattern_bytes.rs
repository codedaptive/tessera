//! `mention_pattern_bytes` and `MENTION_PATTERN_BYTES`: the byte budget of one text-mention pattern (fork orphans.ts
//! `mentionPatternBytes`, `MENTION_PATTERN_BYTES`). The two share this file because their snake_case names are the
//! same file name; the constant is the function's answer outside Windows.

/// Bytes one text-mention pattern may take outside Windows. The search hands the pattern to ripgrep as one argument,
/// and Linux refuses a single argument over 128 KiB (MAX_ARG_STRLEN); half of that leaves room, and it sits well inside
/// macOS's 1 MB cap on argv plus environment.
pub const MENTION_PATTERN_BYTES: usize = 64 * 1024;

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
