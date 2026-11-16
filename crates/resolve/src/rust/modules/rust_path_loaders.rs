//! `rust_path_loaders`: the `#[path]` declarations that load a file the regular rules don't place.

use std::sync::Arc;

use super::rust_path_decl::RustPathDecl;
use super::rust_path_loads::rust_path_loads;
use super::rust_placed_by_name::rust_placed_by_name;
use crate::rust::RustCx;

/// The `#[path]` declarations that load `file`, for a Rust file the regular rules don't place
/// (`rust_placed_by_name`); none for one they do, or a file that is not Rust (fork 4fdda779
/// name-matcher.ts:10255-10270). Only then is every Rust file of the project read for its declarations.
pub(crate) fn rust_path_loaders(file: &str, cx: RustCx) -> Arc<Vec<RustPathDecl>> {
    if let Some(hit) = cx.memo.path_loaders.get(file) {
        return hit;
    }
    let loaders = if !file.ends_with(".rs") || rust_placed_by_name(file, cx) {
        Vec::new()
    } else {
        rust_path_loads(cx).get(file).cloned().unwrap_or_default()
    };
    cx.memo.path_loaders.put(file.to_string(), Arc::new(loaders))
}
