//! A text's length in UTF-16 units, the fork's JavaScript `string.length` (fork 4fdda779
//! src/resolution/frameworks/java.ts:267,369,473,504).

/// The UTF-16 units in `text`, saturating at `u32::MAX`.
pub(super) fn utf16_len(text: &str) -> u32 {
    u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX)
}
