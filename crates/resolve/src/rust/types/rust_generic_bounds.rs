//! `rust_generic_bounds`: parameters belong to the function and impl around their written site.

use super::RustWrittenType;
use crate::resolve::rust::{
    scope::rust_scopes_of,
    scopes::{rust_bounds_of, rust_fn_at, rust_impl_at},
    RustCx,
};

pub(crate) fn rust_generic_bounds(
    name: &str,
    written: &RustWrittenType,
    cx: RustCx,
) -> Option<Vec<String>> {
    if let Some(generics) = &written.generics {
        return rust_bounds_of(name, &[(generics, "")]).map(|_| vec![]);
    }
    let scopes = rust_scopes_of(&written.file, cx)?;
    let mut items = Vec::new();
    if let Some(f) = rust_fn_at(&scopes, written.at) {
        items.push((f.generics.as_str(), f.where_clause.as_str()));
    }
    if let Some(b) = rust_impl_at(&scopes, written.at) {
        items.push((b.generics.as_str(), b.where_clause.as_str()));
    }
    rust_bounds_of(name, &items)
}
