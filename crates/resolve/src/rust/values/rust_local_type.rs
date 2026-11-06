//! `rust_local_type`: only the binding visible at this source site supplies its type.

use super::rust_binding_type;
use crate::resolve::rust::{
    scopes::{rust_binding_at, RustScopes},
    types::RustWrittenType,
    RustCx,
};
use crate::resolve::types::UnresolvedRef;

pub(crate) fn rust_local_type(
    name: &str,
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    if depth > 3 {
        return None;
    }
    let (binding, ambiguous) = rust_binding_at(scopes, name, at)?;
    if ambiguous {
        return None;
    }
    rust_binding_type(binding, scopes, r, cx, depth + 1)
}
