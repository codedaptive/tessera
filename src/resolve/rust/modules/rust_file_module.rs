//! `rust_file_module`: the module a Rust file is, at its own top level.

use super::is_rust_target_root::is_rust_target_root;
use super::rust_module::RustModule;
use super::rust_parent_dir::rust_parent_dir;
use crate::resolve::rust::RustCx;

/// The module `file_path` is at its own top level (the fork's `rustFileModule`): a target root's or a `mod.rs`'s
/// directory is its file's; `src/sync.rs`'s is `src/sync`.
pub(crate) fn rust_file_module(file_path: &str, cx: RustCx) -> RustModule {
    let root = is_rust_target_root(file_path, cx);
    let dir = if root || file_path.ends_with("/mod.rs") || file_path == "mod.rs" {
        rust_parent_dir(file_path).to_string()
    } else {
        file_path.strip_suffix(".rs").unwrap_or(file_path).to_string()
    };
    RustModule { file: file_path.to_string(), dir, block: None, root, alt: None }
}
