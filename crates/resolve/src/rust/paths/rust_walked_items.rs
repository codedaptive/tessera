//! `rust_walked_items`: declarations reached through a module path, in discovery order.

use crate::rust::modules::rust_module_at;
use crate::rust::modules::rust_use_path_items;
use crate::rust::RustCx;
use ::shared::Node;
use std::collections::HashSet;

/// The module walk's items; `None` preserves its distinction from an authoritative empty result.
pub(crate) fn rust_walked_items(
    path: &[String],
    file: &str,
    at: usize,
    cx: RustCx,
) -> Option<Vec<Node>> {
    rust_use_path_items(path, &rust_module_at(file, at, cx), cx, &mut HashSet::new())
}
