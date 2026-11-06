//! Build Vapor's grouped-variable and group-closure prefix map in source pass order.

use super::vapor_route_arguments::vapor_route_arguments;
use std::collections::HashMap;

pub(super) fn vapor_group_prefixes(safe: &str) -> HashMap<String, String> {
    let mut prefixes = HashMap::new();
    if let Ok(pattern) = regex::Regex::new(
        r"(?-u:\b)let\s+([A-Za-z0-9_]+)\s*=\s*([A-Za-z0-9_]+)\.grouped\s*\(([^)]*)\)",
    ) {
        for capture in pattern.captures_iter(safe) {
            let path = vapor_route_arguments(
                prefixes.get(&capture[2]).map_or("", String::as_str),
                &capture[3],
                false,
            );
            prefixes.insert(capture[1].to_string(), path);
        }
    }
    if let Ok(pattern) = regex::Regex::new(
        r"(?-u:\b)([A-Za-z0-9_]+)\.group\s*\(([^)]*)\)\s*\{\s*([A-Za-z0-9_]+)\s+in",
    ) {
        for capture in pattern.captures_iter(safe) {
            let path = vapor_route_arguments(
                prefixes.get(&capture[1]).map_or("", String::as_str),
                &capture[2],
                false,
            );
            prefixes.insert(capture[3].to_string(), path);
        }
    }
    prefixes
}
