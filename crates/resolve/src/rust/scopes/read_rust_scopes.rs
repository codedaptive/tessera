//! `read_rust_scopes`: read a Rust file for its blocks, functions and `impl`s.

use std::sync::OnceLock;

use super::blank_rust_code::blank_rust_code;
use super::brace_events::brace_events;
use super::pair_brackets::pair_brackets;
use super::read_fns::read_fns;
use super::read_impls::read_impls;
use super::rust_scopes::RustScopes;

/// A Rust file read for its bindings (the fork's `readRustScopes`): its blanked text, line starts, paired brackets,
/// functions with bodies, `impl` and `trait` blocks and brace events. A reader, not a parser: each form is read from
/// its keyword. The bindings themselves are read on the first lookup.
pub(crate) fn read_rust_scopes(source: &str) -> RustScopes {
    let code = blank_rust_code(source);
    let mut line_starts = vec![0];
    line_starts.extend(code.match_indices('\n').map(|(i, _)| i + 1));
    let close = pair_brackets(&code);
    let fns = read_fns(&code, &close);
    let impls = read_impls(&code, &close);
    let (events, open_after) = brace_events(code.as_bytes());
    RustScopes {
        code,
        line_starts,
        fns,
        impls,
        close,
        events,
        open_after,
        bindings: OnceLock::new(),
    }
}
