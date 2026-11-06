//! `rust_module_within`: is a module another, or one declared inside it?

use super::rust_module::RustModule;
use crate::resolve::rust::uses::rust_uses_of;
use crate::resolve::rust::RustCx;

/// Whether module `inner` is `outer` or one declared inside it, inline or in a file below its directory (the fork's
/// `rustModuleWithin`).
pub(crate) fn rust_module_within(inner: &RustModule, outer: &RustModule, cx: RustCx) -> bool {
    if inner.file == outer.file {
        let blocks = &rust_uses_of(&inner.file, cx).blocks;
        let mut b = inner.block;
        loop {
            if b == outer.block {
                return true;
            }
            match b {
                None => return false,
                Some(i) => b = blocks.get(i).and_then(|x| x.parent),
            }
        }
    }
    let prefix = if outer.dir.is_empty() { String::new() } else { format!("{}/", outer.dir) };
    inner.file.starts_with(&prefix) && !(outer.dir.is_empty() && outer.block.is_some())
}
