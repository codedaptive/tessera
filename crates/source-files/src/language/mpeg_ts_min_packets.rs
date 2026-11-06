//! `MPEG_TS_MIN_PACKETS`: how many aligned packets make a file video.

/// Consecutive packets whose sync byte must line up before a file counts as video: 3 KB of head. A stream shorter
/// than that is cheap to parse anyway; the cost the check exists for comes from clips hundreds of KB long.
pub(super) const MPEG_TS_MIN_PACKETS: usize = 16;
