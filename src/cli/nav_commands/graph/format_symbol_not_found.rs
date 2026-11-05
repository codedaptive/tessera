//! Exact-symbol misses with distinct fuzzy suggestions.

/// Suggests at most three other names, preserving search order.
pub(crate) fn format_symbol_not_found(symbol: &str, fuzzy_names: &[String]) -> String {
    let mut suggestions = Vec::new();
    for name in fuzzy_names {
        if name != symbol && !suggestions.contains(&name.as_str()) {
            suggestions.push(name.as_str());
        }
        if suggestions.len() == 3 {
            break;
        }
    }
    if suggestions.is_empty() {
        return format!("Symbol \"{symbol}\" not found");
    }
    format!(
        "Symbol \"{symbol}\" not found — did you mean: {}?",
        suggestions.join(", ")
    )
}
