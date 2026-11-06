//! `read_rust_bindings`: the names a read Rust file binds.

use std::collections::HashMap;

use super::bind_closures::bind_closures;
use super::bind_fors::bind_fors;
use super::bind_lets::bind_lets;
use super::bind_matches::bind_matches;
use super::rust_binding::RustBinding;
use super::rust_scopes::RustScopes;

/// Every name the file `read_rust_scopes` read binds (the fork's `readRustBindings`), each with its bindings in the
/// order the passes find them: function and closure parameters, `let`s and `if let` / `while let` conditions, `for`
/// patterns, `match` arms. A name a pattern may bind is bound, typed or not, so that it hides the declarations around
/// it rather than taking their type.
pub(super) fn read_rust_bindings(s: &RustScopes) -> HashMap<String, Vec<RustBinding>> {
    let mut out = HashMap::new();
    bind_closures(s, &mut out);
    bind_lets(s, &mut out);
    bind_fors(s, &mut out);
    bind_matches(s, &mut out);
    out
}
