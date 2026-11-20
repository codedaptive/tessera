//! `read_dirty`: what a checkpoint says about the uncommitted changes under a project root (fork 4fdda779
//! checkpoint.ts:196-230, computeUncommittedHash).

use std::path::{Path, PathBuf};

use ::repo_state::Vcs;

use super::uncommitted_hash::uncommitted_hash;
use super::Dirty;

/// `Dirty::Hash` of the changed paths below `root`, each named relative to the working copy's root (so a subdir
/// project hashes only its own changes, in the form git prints them) and paired with its working-tree content.
/// `Dirty::None` when nothing changed, any vcs answer fails, or `root` cannot be named below the working copy's root,
/// as the fork's null hash.
pub(crate) fn read_dirty(root: &Path, vcs: &dyn Vcs) -> Dirty {
    let paths = match vcs.dirty_paths(root) {
        Ok(paths) if !paths.is_empty() => paths,
        Ok(_) | Err(_) => return Dirty::None,
    };
    let Some(prefix) = vcs
        .working_copy_root(root)
        .ok()
        .and_then(|top| top_prefix(root, &top))
    else {
        return Dirty::None;
    };
    let top_paths: Vec<String> = paths
        .into_iter()
        .map(|path| match prefix.as_str() {
            "" => path,
            prefix => format!("{prefix}/{path}"),
        })
        .collect();
    match vcs.content_ids(root, &top_paths) {
        Ok(contents) => Dirty::Hash(uncommitted_hash(
            &top_paths.into_iter().zip(contents).collect::<Vec<_>>(),
        )),
        Err(_) => Dirty::None,
    }
}

/// `root` relative to `top`, its components joined with `/` (empty when they are the same folder); `None` when
/// `root` is not below `top` or is not UTF-8. Both are resolved to their physical paths first, because git names
/// changed paths from the real top: a root reached through a link (macOS's `/var` for `/private/var`, or an in-repo
/// `alias -> sub`) must give the real folder's prefix. Only when either path cannot be resolved (it does not exist, or
/// cannot be read) are they compared as written.
fn top_prefix(root: &Path, top: &Path) -> Option<String> {
    match (root.canonicalize(), top.canonicalize()) {
        (Ok(root), Ok(top)) => PathBuf::from(root.strip_prefix(top).ok()?),
        _ => PathBuf::from(root.strip_prefix(top).ok()?),
    }
    .components()
    .map(|part| part.as_os_str().to_str())
    .collect::<Option<Vec<_>>>()
    .map(|parts| parts.join("/"))
}
