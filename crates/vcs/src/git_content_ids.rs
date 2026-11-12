//! `git_content_ids`: the blob id of each path's working-tree bytes, in one batched hash-object call.

use super::git_run_with_input::git_run_with_input;
use super::git_working_copy_root::git_working_copy_root;
use super::hash_ids_reply::hash_ids_reply;
use super::reply_text::reply_text;
use super::stdin_path_line::stdin_path_line;
use super::unhashed_content::unhashed_content;
use super::{GitEnvPolicy, PathContent, VcsError};
use std::path::Path;

/// For each of `paths` (relative to the root of `dir`'s working copy), in the order given: Missing or Folder as
/// `unhashed_content` finds it, else the id `git hash-object --stdin-paths` prints for it, run at the root with
/// every such path sent C-quoted (`stdin_path_line`). Empty `paths` runs no git. A file hash-object cannot read
/// makes it exit non-zero, which is Failed for the whole answer (the fork's null hash). The fork's
/// `computeUncommittedHash` (4fdda779 src/extensions/host/fresh/checkpoint.ts:196-230), less its status listing
/// and its sorted hash.
pub(crate) fn git_content_ids(
    policy: GitEnvPolicy,
    dir: &Path,
    paths: &[String],
) -> Result<Vec<PathContent>, VcsError> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let root = git_working_copy_root(policy, dir)?;
    let mut answers: Vec<Option<PathContent>> = paths.iter().map(|path| unhashed_content(&root.join(path))).collect();
    let count = answers.iter().filter(|answer| answer.is_none()).count();
    if count > 0 {
        let input: Vec<u8> = paths
            .iter()
            .zip(&answers)
            .filter(|(_, answer)| answer.is_none())
            .flat_map(|(path, _)| stdin_path_line(path.as_bytes()))
            .collect();
        let reply = git_run_with_input(&root, &["hash-object", "--stdin-paths"], policy, Some(&input));
        // hash_ids_reply gave exactly `count` ids, one for each answer still None, so every answer is filled.
        let mut ids = hash_ids_reply(&reply_text(reply)?, count)?.into_iter();
        for answer in answers.iter_mut().filter(|answer| answer.is_none()) {
            *answer = ids.next().map(PathContent::Id);
        }
    }
    Ok(answers.into_iter().flatten().collect())
}
