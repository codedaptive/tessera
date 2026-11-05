use super::rg_bytes::rg_bytes;
use serde_json::Value;

/// Port of grep-core.ts `matchColumn`: the first submatch's byte offset measured in decoded UTF-16 units.
pub(crate) fn match_column(lines: &Value, submatches: &Value) -> Option<u32> {
    let start = usize::try_from(submatches.as_array()?.first()?["start"].as_u64()?).ok()?;
    let raw = rg_bytes(lines)?;
    u32::try_from(
        String::from_utf8_lossy(&raw[..start.min(raw.len())])
            .encode_utf16()
            .count(),
    )
    .ok()
}
