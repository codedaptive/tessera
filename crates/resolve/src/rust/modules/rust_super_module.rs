//! `rust_super_module`: the module a module is declared in, what `super::` names.

use super::rust_file_module::rust_file_module;
use super::rust_join::rust_join;
use super::rust_module::RustModule;
use super::rust_module_at::rust_module_at;
use super::rust_parent_dir::rust_parent_dir;
use super::rust_path_claim::rust_path_claim;
use crate::rust::uses::rust_uses_of;
use crate::rust::RustCx;

/// The module `m` is declared in (fork 4fdda779 name-matcher.ts:10443-10456): an inline module's parent block or file;
/// for a file one `#[path]` loads, the module that declaration is written in, wherever the file lies; for another
/// file's module, the `mod.rs`, `<dir>.rs`, `lib.rs` or `main.rs` of its directory's parent. `None` above a crate's
/// root.
pub(crate) fn rust_super_module(m: &RustModule, cx: RustCx) -> Option<RustModule> {
    if let Some(block) = m.block {
        let parent = rust_uses_of(&m.file, cx).blocks.get(block).and_then(|b| b.parent);
        return Some(match parent {
            Some(p) => RustModule {
                file: m.file.clone(),
                dir: rust_parent_dir(&m.dir).to_string(),
                block: Some(p),
                root: false,
                alt: None,
            },
            None => rust_file_module(&m.file, cx),
        });
    }
    if let Some(claim) = rust_path_claim(&m.file, cx) {
        return Some(rust_module_at(&claim.file, claim.at, cx));
    }
    if m.root {
        return None;
    }
    let dir = rust_parent_dir(&m.dir);
    let mut files = vec![rust_join(dir, "mod.rs")];
    if !dir.is_empty() {
        files.push(format!("{dir}.rs"));
    }
    files.extend([rust_join(dir, "lib.rs"), rust_join(dir, "main.rs")]);
    files.into_iter().find(|f| cx.ctx.file_exists(f)).map(|f| rust_file_module(&f, cx))
}
