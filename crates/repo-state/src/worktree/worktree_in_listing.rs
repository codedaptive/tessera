//! `worktree_in_listing`: whether a worktree is one of the roots git listed, by device and inode.

use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::ListingVerdict;

/// The identity half of the fork's `verdictFromListing` (teardown.ts:296-335, fork 4fdda779). `Listed` when a
/// root in `listed` is the same directory as `worktree` (same device and inode, links followed); `NotListed` when
/// none is and every root was checked; `Unchecked` otherwise. `worktree`'s identity unreadable or inode 0 gives
/// `Unchecked`, and so does a line break in its path, since git's porcelain listing cannot carry one. A root that
/// is not absolute, or whose stat fails other than by absence, or reports inode 0, is unchecked; a root with
/// nothing at it (a prunable entry) is skipped.
pub fn worktree_in_listing(worktree: &Path, listed: &[PathBuf]) -> ListingVerdict {
    if worktree.as_os_str().as_bytes().iter().any(|b| matches!(b, b'\r' | b'\n')) {
        return ListingVerdict::Unchecked;
    }
    // An inode of 0 identifies nothing (some filesystems report no inodes).
    let Some(own) = fs::metadata(worktree).ok().filter(|meta| meta.ino() != 0) else {
        return ListingVerdict::Unchecked;
    };
    let mut unchecked = false;
    for entry in listed {
        match is_same_directory(entry, &own) {
            Some(true) => return ListingVerdict::Listed,
            Some(false) => {}
            None => unchecked = true,
        }
    }
    if unchecked {
        ListingVerdict::Unchecked
    } else {
        ListingVerdict::NotListed
    }
}

/// Whether `entry` is the directory `own` describes; `Some(false)` when nothing is at `entry`, `None` when it
/// cannot be checked.
fn is_same_directory(entry: &Path, own: &Metadata) -> Option<bool> {
    if !entry.is_absolute() {
        return None;
    }
    match fs::metadata(entry) {
        Err(err) => matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory).then_some(false),
        Ok(meta) if meta.ino() == 0 => None,
        Ok(meta) => Some(meta.dev() == own.dev() && meta.ino() == own.ino()),
    }
}
