//! `read_dot_git_entry`: read a folder's own `.git` entry from the filesystem.

use super::dot_git_entry::DotGitEntry;
use std::fs;
use std::path::Path;

/// What `dir/.git` is: a folder, a file's text, or absent. Same checks as the fork's `resolveGitDir` (4fdda779
/// src/extraction/index.ts:499-512): metadata follows symlinks; an unreadable file counts as absent.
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
