//! `git_content_ids`: the blob id of each path's working-tree bytes, in one batched hash-object call.

use super::git_top_level::git_top_level;
use super::path_contents_at::path_contents_at;
use super::{GitEnvPolicy, PathContent, VcsError};
use std::path::Path;

/// For each of `paths` (relative to the top level of `dir`'s working copy), in the order given, its content as
/// `path_contents_at` reads it at that top level: Missing or Folder as `unhashed_content` finds it, else the id
/// `git hash-object --stdin-paths` prints for it, run at the top level with every such path sent C-quoted
/// (`stdin_path_line`). The top level is `git_top_level`'s (the fork's `gitTopLevel`: one LF dropped, so a top level
/// ending in a space is kept). Empty `paths` runs no git. A file hash-object cannot read makes it exit non-zero,
/// which is Failed for the whole answer (the fork's null hash). The fork's `computeUncommittedHash` (4fdda779
/// src/extensions/host/fresh/checkpoint.ts:196-230), less its status listing and its sorted hash.
pub(crate) fn git_content_ids(
    policy: GitEnvPolicy,
    dir: &Path,
    paths: &[String],
) -> Result<Vec<PathContent>, VcsError> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let top = git_top_level(policy, dir)?;
    path_contents_at(policy, &top, &paths.iter().map(|path| path.as_bytes()).collect::<Vec<_>>())
}
