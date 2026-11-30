//! `GoTypeSpec`: a Go type declaration as written.

use std::collections::HashMap;
use std::rc::Rc;

/// A Go type declaration as written (fork `GoTypeSpec`, `src/resolution/name-matcher.ts:26830-26836`).
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct GoTypeSpec {
    /// `type A = B`.
    pub(crate) alias: bool,
    /// Its type parameters with their constraints.
    pub(crate) params: Rc<HashMap<String, String>>,
    /// The type parameters' names in the order written, which the fork's `Map` keeps and a generic receiver's
    /// type arguments follow.
    pub(crate) param_names: Vec<String>,
    /// The type after its name: `[]Schema`, `struct { … }`, `model.Item`.
    pub(crate) underlying: String,
}
