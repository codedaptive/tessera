//! `rust_deref_target`: a custom pointer's Target, read in its impl's lexical scope.

use super::{rust_captures, RustWrittenType};
use crate::rust::scope::parse_rust_impl_header;
use crate::rust::scope::rust_scopes_of;
use crate::rust::RustCx;

pub(crate) fn rust_deref_target(
    name: &str,
    files: &[String],
    cx: RustCx,
) -> Option<RustWrittenType> {
    for file in files {
        let Some(scopes) = rust_scopes_of(file, cx) else {
            continue;
        };
        for b in &scopes.impls {
            let Some(h) = parse_rust_impl_header(&scopes.code[b.at..b.from]) else {
                continue;
            };
            if h.trait_name != "Deref" || h.self_ty != name {
                continue;
            }
            if let Some(m) = rust_captures(
                r"\btype\s+Target\s*=\s*([^;]+);",
                scopes
                    .code
                    .get(b.from + 1..(b.from + 601).min(scopes.code.len()))
                    .unwrap_or_default(),
            ) {
                return Some(RustWrittenType {
                    text: m[1].trim().to_string(),
                    file: file.clone(),
                    at: b.from + 1,
                    ..Default::default()
                });
            }
        }
    }
    None
}
