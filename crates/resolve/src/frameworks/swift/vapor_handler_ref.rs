//! Encode explicit type owners and known receiver types; otherwise use a bare Vapor handler name.

use std::collections::HashMap;

pub(super) fn vapor_handler_ref(
    expr: &str,
    receiver_types: &HashMap<String, String>,
) -> Option<String> {
    let mut segments: Vec<&str> = expr.split('.').filter(|part| !part.is_empty()).collect();
    let method = segments.pop()?;
    if matches!(segments.first(), Some(&"self" | &"Self")) {
        segments.remove(0);
    }
    let Some(first) = segments.first() else {
        return Some(format!("@{method}"));
    };
    if first.starts_with(|ch: char| ch.is_ascii_uppercase()) {
        return Some(format!("{}@{method}", segments.join(".")));
    }
    if segments.len() == 1 {
        if let Some(owner) = receiver_types.get(*first) {
            return Some(format!("{owner}@{method}"));
        }
    }
    Some(format!("@{method}"))
}
