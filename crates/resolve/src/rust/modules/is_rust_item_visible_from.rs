//! `is_rust_item_visible_from`: can a reference's file name this Rust item, by its own `pub`?

use super::is_rust_module_item_kind::is_rust_module_item_kind;
use super::rust_file_under::rust_file_under;
use super::rust_module_dir::rust_module_dir;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::Visibility;

/// Whether `r`'s file can name the Rust item `candidate` (fork 4fdda779 name-matcher.ts:10797-10800). A private one
/// (no `pub` of any form) is named only in its own module and the modules inside it: a `type Result` in
/// `src/build/patch.rs` is `build::patch`'s, seen in that file, under `src/build/patch/` and in files a `#[path]`
/// written inside it loads, never through `use crate::Result` elsewhere. A `mod.rs`, `lib.rs` or `main.rs` is the
/// module of its whole directory. Anything else (another language, a public item, a member) is visible here.
pub(crate) fn is_rust_item_visible_from(candidate: &Node, r: &UnresolvedRef, cx: RustCx) -> bool {
    if candidate.language != Language::Rust
        || candidate.visibility != Some(Visibility::Private)
        || !is_rust_module_item_kind(candidate.kind)
    {
        return true;
    }
    candidate.file_path == r.file_path
        || rust_file_under(&r.file_path, &rust_module_dir(&candidate.file_path), &candidate.file_path, cx)
}
