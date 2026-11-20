//! `path_contents_at`: what the working tree holds at each path below a top level, in one batched hash-object call.

use super::git_run_with_input::git_run_with_input;
use super::hash_ids_reply::hash_ids_reply;
use super::reply_text::reply_text;
use super::stdin_path_line::stdin_path_line;
use super::unhashed_content::unhashed_content;
use super::{GitEnvPolicy, PathContent, VcsError};
use std::path::{Path, PathBuf};

/// For each of `paths` (raw bytes, relative to `top`), in the order given: Missing or Folder as `unhashed_content`
/// finds it at `top` joined with the path, else the id `git hash-object --stdin-paths` prints for it, run at `top`
/// with every such path sent C-quoted (`stdin_path_line`), the ids matched by `hash_ids_reply`'s count check. No git
/// runs when no path needs hashing, so empty `paths` runs none. A file hash-object cannot read makes it exit
/// non-zero, which is Failed for the whole answer (the fork's null hash). The fork's `lstatSync` step and
/// hash-object call (4fdda779 src/extensions/host/fresh/checkpoint.ts:203-219).
pub(crate) fn path_contents_at(
    policy: GitEnvPolicy,
    top: &Path,
    paths: &[&[u8]],
) -> Result<Vec<PathContent>, VcsError> {
    let mut answers: Vec<Option<PathContent>> =
        paths.iter().map(|path| unhashed_content(&top.join(path_of(path)))).collect();
    let count = answers.iter().filter(|answer| answer.is_none()).count();
    if count > 0 {
        let input: Vec<u8> = paths
            .iter()
            .zip(&answers)
            .filter(|(_, answer)| answer.is_none())
            .flat_map(|(path, _)| stdin_path_line(path))
            .collect();
        let reply = git_run_with_input(top, &["hash-object", "--stdin-paths"], policy, Some(&input));
        // hash_ids_reply gave exactly `count` ids, one for each answer still None, so every answer is filled.
        let mut ids = hash_ids_reply(&reply_text(reply)?, count)?.into_iter();
        for answer in answers.iter_mut().filter(|answer| answer.is_none()) {
            *answer = ids.next().map(PathContent::Id);
        }
    }
    Ok(answers.into_iter().flatten().collect())
}

/// The path git printed as `bytes`: those very bytes, since a unix file name is any bytes but NUL and `/`.
#[cfg(unix)]
fn path_of(bytes: &[u8]) -> PathBuf {
    PathBuf::from(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(bytes))
}

/// The path git printed as `bytes`, decoded as lossy UTF-8: off unix a path is not raw bytes.
#[cfg(not(unix))]
fn path_of(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}
