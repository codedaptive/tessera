//! `file_at_revision_reply`: a `git show <revision>:./<path>` reply read as the file's text.

use super::git_reply::GitReply;
use super::reply_error::reply_error;
use super::VcsError;

/// The fork runner's `maxBuffer` (4fdda779 src/extensions/queries/shared/git.ts): past it the fork's read gets null, so
/// a longer answer is Failed rather than text.
const MAX_FILE_BYTES: usize = 64 * 1024 * 1024;

/// Exit 0 is the file's text, untrimmed, invalid UTF-8 replaced with U+FFFD as the fork's utf8 decoding does, and
/// Failed past `MAX_FILE_BYTES`. Exit 128 with any of git's three "no file at that path" messages is None: the path
/// "does not exist in" the revision; it "exists on disk, but not in" it; or it "exists, but not" there because the
/// revision has it under the asking folder's prefix twice (`sub/sub/a.txt` for `a.txt` asked from `sub`). Anything
/// else is read by `reply_error`.
pub(crate) fn file_at_revision_reply(reply: GitReply) -> Result<Option<String>, VcsError> {
    match reply {
        GitReply::Ok(bytes) if bytes.len() > MAX_FILE_BYTES => {
            Err(VcsError::Failed("file larger than 64 MiB".to_string()))
        }
        GitReply::Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        GitReply::Exit { status: Some(128), stderr }
            if stderr.contains("does not exist in '")
                || stderr.contains("exists on disk, but not in '")
                || stderr.contains("exists, but not '") =>
        {
            Ok(None)
        }
        other => Err(reply_error(other)),
    }
}
