//! Read Vapor's HTTP `use:` routes, keeping the argument split linear.

use super::{vapor_handler_ref::vapor_handler_ref, vapor_route_arguments::vapor_route_arguments};
use crate::frameworks::route_node::route_node;
use crate::frameworks::source_site::source_site;
use crate::frameworks::FrameworkExtractionResult;
use ::shared::EdgeKind;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// `receiver.verb(args…, use: handler)`: group 1 the receiver, 2 the verb, 3 the arguments, 4 the handler.
/// Every repetition consumes its comma; a `use:` without that separator is not a route.
static USE_ROUTE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)([A-Za-z0-9_]+)\.(get|post|put|patch|delete|head|options)\s*\(\s*((?:[^,()]+,)*\s*)use:\s*([A-Za-z_][A-Za-z0-9_.]*)",
    )
});

pub(super) fn vapor_use_routes(
    file: &str,
    original: &str,
    safe: &str,
    groups: &HashMap<String, String>,
    receivers: &HashMap<String, String>,
    updated_at: i64,
) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Ok(pattern) = USE_ROUTE.as_ref() else {
        return result;
    };
    for capture in pattern.captures_iter(safe) {
        let Some(matched) = capture.get(0) else {
            continue;
        };
        let path = vapor_route_arguments(
            groups.get(&capture[1]).map_or("", String::as_str),
            &capture[3],
            false,
        );
        let node = route_node(
            file,
            original,
            matched.range(),
            &capture[2].to_uppercase(),
            &path,
            updated_at,
        );
        if let Some(handler) = vapor_handler_ref(&capture[4], receivers) {
            result
                .references
                .push(source_site(&node, handler, EdgeKind::References));
        }
        result.nodes.push(node);
    }
    result
}
