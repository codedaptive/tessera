//! Actix and Rocket HTTP attributes, with the next newline-prefixed function as their handler.

use crate::frameworks::route_node::route_node;
use crate::frameworks::source_site::source_site;
use crate::frameworks::FrameworkExtractionResult;
use ::shared::EdgeKind;
use ::shared::Language;

pub(super) fn rust_attribute_routes(file: &str, original: &str, safe: &str) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Ok(attributes) = regex::Regex::new(r##"#\[(get|post|put|patch|delete|head|options)\s*\(\s*["']([^"']+)["'][^\]]*\)\]"##) else {
        return result;
    };
    let Ok(function) = regex::Regex::new(r"\n\s*(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)") else {
        return result;
    };
    for capture in attributes.captures_iter(safe) {
        let Some(matched) = capture.get(0) else { continue; };
        let mut node = route_node(file, original, matched.range(), &capture[1].to_uppercase(), &capture[2]);
        node.language = Language::Rust;
        if let Some(handler) = function.captures(&safe[matched.end()..]) {
            result.references.push(source_site(&node, handler[1].to_string(), EdgeKind::References));
        }
        result.nodes.push(node);
    }
    result
}
