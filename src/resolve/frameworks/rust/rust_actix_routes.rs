//! Actix resource chains and app-level routes take their handler from `.to(...)`.

use super::push_rust_route::push_rust_route;
use crate::resolve::frameworks::FrameworkExtractionResult;

fn chain_end(safe: &str, after: usize) -> usize {
    let tail = &safe[after..];
    // The fork caps a resource chain at 500 UTF-16 units to prevent matching routes too far beyond it.
    let limit = tail.char_indices().scan(0, |units, (i, ch)| {
        *units += ch.len_utf16();
        Some((i, *units))
    }).find(|(_, units)| *units > 500).map_or(safe.len(), |(i, _)| after + i);
    let end = safe[after..].find("web::resource").map_or(limit, |i| limit.min(after + i));
    let mut depth = 0i64;
    for (i, byte) in safe[after..end].bytes().enumerate() {
        match byte {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth < 0 { return after + i; }
            }
            _ => {}
        }
    }
    end
}

pub(super) fn rust_actix_routes(file: &str, original: &str, safe: &str) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Ok(resources) = regex::Regex::new(r#"web::resource\s*\(\s*"([^"]+)"\s*\)"#) else { return result; };
    let Ok(methods) = regex::Regex::new(r"web::(get|post|put|patch|delete|head)\s*\(\s*\)\s*\.to\s*\(\s*([A-Za-z_][A-Za-z0-9_:]*)") else { return result; };
    let Ok(direct) = regex::Regex::new(r"^\s*\.to\s*\(\s*([A-Za-z_][A-Za-z0-9_:]*)") else { return result; };
    for resource in resources.captures_iter(safe) {
        let Some(matched) = resource.get(0) else { continue; };
        let after = matched.end();
        let chain = &safe[after..chain_end(safe, after)];
        let mut found = false;
        for method in methods.captures_iter(chain) {
            let (Some(verb), Some(handler)) = (method.get(0), method.get(2)) else { continue; };
            // The fork counts chain newlines from the resource's starting line, not its closing parenthesis.
            let newlines = chain[..verb.start()].bytes().filter(|b| *b == b'\n').count();
            let at = if newlines == 0 { matched.start() } else {
                safe[matched.start()..].match_indices('\n').nth(newlines - 1)
                    .map_or(matched.start(), |(i, _)| matched.start() + i + 1)
            };
            push_rust_route(&mut result, file, original, at, &method[1], &resource[1],
                after + handler.start()..after + handler.end());
            found = true;
        }
        if !found {
            if let Some(handler) = direct.captures(chain).and_then(|c| c.get(1)) {
                push_rust_route(&mut result, file, original, matched.start(), "ANY", &resource[1],
                    after + handler.start()..after + handler.end());
            }
        }
    }
    let Ok(app_routes) = regex::Regex::new(r#"\.route\s*\(\s*"([^"]+)"\s*,\s*web::(get|post|put|patch|delete|head)\s*\(\s*\)\s*\.to\s*\(\s*([A-Za-z_][A-Za-z0-9_:]*)"#) else { return result; };
    for route in app_routes.captures_iter(safe) {
        let (Some(matched), Some(handler)) = (route.get(0), route.get(3)) else { continue; };
        push_rust_route(&mut result, file, original, matched.start(), &route[2], &route[1], handler.range());
    }
    result
}
