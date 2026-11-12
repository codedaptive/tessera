//! `read_dot_git_entry`: read a folder's own `.git` entry from the filesystem.

use super::dot_git_entry::DotGitEntry;
use std::fs;
use std::path::Path;

/// What `dir/.git` is: a folder, a file's text, or absent. Same checks as
/// crates/source-files/src/discover/git/resolve_git_dir.rs:11-19 (metadata follows symlinks; an unreadable file
/// counts as absent). A copy while source-files has no vcs dependency (S-103, S-102 step 1); extract's follow-up
/// to r24-vcs-source-files removes source-files' copy.
pub(crate) fn read_dot_git_entry(dir: &Path) -> DotGitEntry {
    let git_path = dir.join(".git");
    match fs::metadata(&git_path) {
        Ok(metadata) if metadata.is_dir() => DotGitEntry::Folder,
        Ok(metadata) if metadata.is_file() => {
            fs::read_to_string(&git_path).map_or(DotGitEntry::Absent, DotGitEntry::Pointer)
        }
        _ => DotGitEntry::Absent,
    }
}
