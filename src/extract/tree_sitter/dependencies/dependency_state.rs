//! File-local dependency candidates, same-file value targets and C++ local function-pointer bindings.

use super::{FnRefCandidate, ValueRefScope};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(crate) struct DependencyState {
    pub candidates: Vec<FnRefCandidate>,
    pub captured: HashSet<(usize, String)>,
    pub targets: HashMap<String, (String, usize)>,
    pub scopes: Vec<ValueRefScope>,
    /// Enclosing symbol id, then local name, then the `&fn` targets bound to it in first-bound order
    /// (f2b04c92 tree-sitter.ts:876 `cppLocalFnPtrs`).
    pub cpp_fn_ptrs: HashMap<String, HashMap<String, Vec<String>>>,
}
