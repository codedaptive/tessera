//! `MENTION_PATTERN_BYTES`: the byte budget of one text-mention pattern outside Windows (fork orphans.ts
//! `MENTION_PATTERN_BYTES`).

/// Bytes one text-mention pattern may take outside Windows. The search hands the pattern to ripgrep as one argument,
/// and Linux refuses a single argument over 128 KiB (MAX_ARG_STRLEN); half of that leaves room, and it sits well inside
/// macOS's 1 MB cap on argv plus environment.
pub const MENTION_PATTERN_BYTES: usize = 64 * 1024;
