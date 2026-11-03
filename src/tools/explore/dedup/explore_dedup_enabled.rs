//! Dedup requires host opt-in: a socket need not be a conversation boundary.
pub fn explore_dedup_enabled(value: Option<&str>) -> bool {
    value.is_some_and(|s| {
        matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "on" | "yes"
        )
    })
}
