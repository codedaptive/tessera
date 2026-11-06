//! Preserve the clamped number, then apply each operation's own integer boundary.
use super::explore_file_limits::ExploreFileLimits;
use ::tool_support::handlers::clamped_number;
use serde_json::{Map, Value};

pub(crate) fn resolve_explore_file_limits(
    args: &Map<String, Value>,
    fallback: usize,
) -> Result<ExploreFileLimits, String> {
    let raw = clamped_number(
        args,
        "maxFiles",
        f64::from(u32::try_from(fallback).map_err(|e| e.to_string())?),
        1.0,
        20.0,
    );
    Ok(ExploreFileLimits {
        raw,
        pin_cap: (1_u8..=20)
            .find(|n| f64::from(*n) >= raw)
            .map_or(20, usize::from),
        allocation_cap: (1_u8..=20)
            .rev()
            .find(|n| f64::from(*n) <= raw)
            .map_or(1, usize::from),
    })
}
