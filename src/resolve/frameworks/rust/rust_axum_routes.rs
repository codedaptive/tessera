//! Axum's balanced `.route` calls expose only the top-level method-router chain.

use super::push_rust_route::push_rust_route;
use crate::resolve::frameworks::FrameworkExtractionResult;

fn matching_paren(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, byte) in text.bytes().enumerate().skip(open) {
        match byte {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 { return Some(i); }
            }
            _ => {}
        }
    }
    None
}

pub(super) fn rust_axum_routes(file: &str, original: &str, safe: &str) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Ok(routes) = regex::Regex::new(r"\.route\s*\(") else { return result; };
    let Ok(paths) = regex::Regex::new(r#"^\s*"([^"]+)"\s*,"#) else { return result; };
    let Ok(methods) = regex::Regex::new(r"(?-u:\b)(get|post|put|patch|delete|head|options|trace)\s*\(\s*([A-Za-z_][A-Za-z0-9_:]*)") else { return result; };
    for route in routes.find_iter(safe) {
        let open = route.end() - 1;
        let Some(close) = matching_paren(safe, open) else { continue; };
        let args = &safe[open + 1..close];
        let Some(path) = paths.captures(args) else { continue; };
        let Some(prefix) = path.get(0) else { continue; };
        let body_at = open + 1 + prefix.end();
        let body = &safe[body_at..close];
        let mut depth = 0i64;
        let mut scanned = 0;
        for method in methods.captures_iter(body) {
            let (Some(matched), Some(handler)) = (method.get(0), method.get(2)) else { continue; };
            for byte in body[scanned..matched.start()].bytes() {
                match byte { b'(' => depth += 1, b')' => depth -= 1, _ => {} }
            }
            scanned = matched.start();
            if depth > 0 { continue; }
            push_rust_route(&mut result, file, original, route.start(), &method[1], &path[1],
                body_at + handler.start()..body_at + handler.end());
        }
    }
    result
}
