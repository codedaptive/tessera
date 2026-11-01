//! `rust_glob_covers`: does one of a file's globs name a candidate's module?

use super::rust_module_name::rust_module_name;
use super::rust_parent_dir::rust_parent_dir;
use crate::resolve::rust::uses::RustUses;
use crate::resolve::types::UnresolvedRef;
use crate::shared::Node;

/// Whether one of the file's globs brings in `candidate`'s module by its name (the fork's `rustGlobCovers`): a glob
/// over the module the candidate's file is, or `use super::*` in a child module, which reaches the parent's file or
/// a sibling in the parent's directory.
pub(crate) fn rust_glob_covers(uses: &RustUses, candidate: &Node, r: &UnresolvedRef) -> bool {
    if uses.globs.contains(rust_module_name(&candidate.file_path)) {
        return true;
    }
    if !uses.globs.contains("super") {
        return false;
    }
    let at = rust_parent_dir(&candidate.file_path);
    let own = rust_parent_dir(&r.file_path);
    at == own || at == rust_parent_dir(own)
}
