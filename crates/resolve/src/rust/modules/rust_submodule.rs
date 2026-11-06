//! `rust_submodule`: the module a module declares under a name.

use super::rust_join::rust_join;
use super::rust_module::RustModule;
use super::rust_walk_modules::rust_walk_modules;
use super::walked::Walked;
use crate::rust::uses::rust_block_at;
use crate::rust::uses::rust_uses_of;
use crate::rust::RustCx;

/// How many `pub use` hops the walk follows through re-exported modules.
const MAX_DEPTH: usize = 8;

/// The module `name` that `m` declares (the fork's `rustSubmodule`): inline (`mod name { … }`), else `<name>.rs` or
/// `<name>/mod.rs` in its directory, else one it passes on under that name (dioxus's `pub use dioxus_hooks as
/// hooks;`). `None` for one a `#[path]` puts elsewhere (tokio's `process::imp` is `unix/mod.rs` or `windows.rs` by
/// cfg), as for one with no file.
pub(crate) fn rust_submodule(m: &RustModule, name: &str, cx: RustCx, depth: usize) -> Option<RustModule> {
    let dir = rust_join(&m.dir, name);
    let layout = rust_uses_of(&m.file, cx);
    if layout.path_mods.contains(name) {
        return None;
    }
    if let Some(i) = layout.blocks.iter().position(|b| b.name == name && b.parent == m.block) {
        return Some(RustModule { file: m.file.clone(), dir, block: Some(i), root: false, alt: None });
    }
    for file in [format!("{dir}.rs"), format!("{dir}/mod.rs")] {
        if cx.ctx.file_exists(&file) {
            return Some(RustModule { file, dir, block: None, root: false, alt: None });
        }
    }
    if depth >= MAX_DEPTH {
        return None;
    }
    let paths = layout.paths.get(name)?;
    paths
        .iter()
        .filter(|p| p.scope.is_none() && rust_block_at(&layout.blocks, p.at) == m.block)
        .find_map(|p| match rust_walk_modules(&p.segs, m, cx, depth + 1) {
            Some(Walked::Module(passed)) => Some(passed),
            _ => None,
        })
}
