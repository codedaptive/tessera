//! `MENTION_PATTERN_BYTES`: the byte budget of one text-mention pattern outside Windows (fork orphans.ts
//! `MENTION_PATTERN_BYTES`).

/// Bytes one text-mention pattern may take outside Windows. The budget sizes each batch of names, and with the hit cap
/// (`MENTION_SEARCH_CAP`) a batch's size decides which names share a capped search, and so which mentions and mention
/// counts orphans reports; the value is the fork's, so those answers match the fork's.
pub const MENTION_PATTERN_BYTES: usize = 64 * 1024;
