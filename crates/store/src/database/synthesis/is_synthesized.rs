//! `is_synthesized`: whether an edge's metadata marks it as made by synthesis.

use serde_json::Value;

/// True when `metadata` parses as a JSON object whose top-level `synthesizedBy` is present and not `null`. This is
/// the fork's `SYNTHESIZED_EDGE` test (fork 4fdda779, `src/db/synthesis-stage.ts`): `CASE WHEN json_valid(metadata)
/// THEN json_extract(metadata, '$.synthesizedBy') END IS NOT NULL`, where any non-null value counts, `false` and `0`
/// included, and text that is not JSON never does.
pub(in crate::database) fn is_synthesized(metadata: &str) -> bool {
    serde_json::from_str::<Value>(metadata)
        .ok()
        .and_then(|value| value.get("synthesizedBy").map(|by| !by.is_null()))
        .unwrap_or(false)
}
