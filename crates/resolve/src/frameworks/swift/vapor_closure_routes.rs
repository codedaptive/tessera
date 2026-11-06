//! Extract trailing HTTP/WebSocket route closures using line-prefix, receiver and URL guards.

use super::{
    closing_brace::closing_brace, closure_call_names::closure_call_names,
    vapor_route_arguments::vapor_route_arguments,
};
use crate::frameworks::route_node::route_node;
use crate::frameworks::source_site::source_site;
use crate::frameworks::FrameworkExtractionResult;
use ::shared::EdgeKind;
use std::collections::HashMap;

fn registration(safe: &str, start: usize, receiver: &str, args: &str) -> bool {
    if receiver == "client" {
        return false;
    }
    if regex::Regex::new(r#"(?-u:\b)use:|^\s*"https?:"#).is_ok_and(|pattern| pattern.is_match(args))
    {
        return false;
    }
    let line_start = safe[..start].rfind('\n').map_or(0, |at| at + 1);
    regex::Regex::new(r"^\s*(?:(?:try|await)\s+)*$")
        .is_ok_and(|pattern| pattern.is_match(&safe[line_start..start]))
}

fn method_and_args(verb: &str, args: &str) -> Option<(String, String)> {
    match verb {
        "webSocket" => Some(("WS".to_string(), args.to_string())),
        "on" => {
            let pattern = regex::Regex::new(r"(?s)^\s*\.([A-Z]+)\s*,?(.*)$").ok()?;
            let capture = pattern.captures(args)?;
            Some((capture[1].to_string(), capture[2].to_string()))
        }
        _ => Some((verb.to_uppercase(), args.to_string())),
    }
}

pub(super) fn vapor_closure_routes(
    file: &str,
    original: &str,
    safe: &str,
    groups: &HashMap<String, String>,
) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Ok(pattern) = regex::Regex::new(
        r"(?-u:\b)([A-Za-z0-9_]+)\.(get|post|put|patch|delete|head|options|webSocket|on)\s*\(([^()]*)\)\s*\{",
    ) else {
        return result;
    };
    for capture in pattern.captures_iter(safe) {
        let Some(matched) = capture.get(0) else {
            continue;
        };
        if !registration(safe, matched.start(), &capture[1], &capture[3]) {
            continue;
        }
        let Some((verb, args)) = method_and_args(&capture[2], &capture[3]) else {
            continue;
        };
        let path = vapor_route_arguments(
            groups.get(&capture[1]).map_or("", String::as_str),
            &args,
            false,
        );
        let node = route_node(file, original, matched.range(), &verb, &path);
        let open = matched.end() - 1;
        if let Some(close) = closing_brace(safe, open) {
            for name in closure_call_names(&safe[open + 1..close]) {
                result
                    .references
                    .push(source_site(&node, name, EdgeKind::Calls));
            }
        }
        result.nodes.push(node);
    }
    result
}
