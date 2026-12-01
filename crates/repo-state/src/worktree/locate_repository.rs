//! `locate_repository`: a worktree's git common dir, read from its `.git` file or taken from the record.

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use super::LocatedRepository;

/// The fork's `locateRepository` with `dotGitKind` and `readPrefixedLine` (teardown.ts:223-294, fork 4fdda779),
/// reading files only. When `<worktree>/.git` is a file (following links): its first line `gitdir: <admin>`, then
/// `<admin>/commondir`'s first line, each resolved lexically against the folder holding it as `path.resolve` does;
/// the common dir found must be an existing directory, and comes back with `from_git_file: true`. When `.git` is
/// missing or a directory: `recorded_common_dir`, if it is an existing directory, with `from_git_file: false`.
/// `None` when the `.git` entry cannot be told (an lstat error other than absence, a link whose target cannot be
/// reached, neither file nor directory), when either line is unreadable, does not start right or is empty, or when
/// no existing common dir is found.
pub fn locate_repository(worktree: &Path, recorded_common_dir: Option<&Path>) -> Option<LocatedRepository> {
    let dot_git = worktree.join(".git");
    if dot_git_is_file(&dot_git)? {
        let admin_dir = resolve(worktree, &read_prefixed_line(&dot_git, "gitdir: ")?);
        // Only a linked worktree's administrative directory has a `commondir`.
        let common_dir = resolve(&admin_dir, &read_prefixed_line(&admin_dir.join("commondir"), "")?);
        return is_existing_directory(&common_dir).then_some(LocatedRepository { common_dir, from_git_file: true });
    }
    recorded_common_dir
        .filter(|dir| is_existing_directory(dir))
        .map(|dir| LocatedRepository { common_dir: dir.to_path_buf(), from_git_file: false })
}

/// `Some(true)` for a file at `dot_git`, `Some(false)` for nothing there or a directory, `None` when it cannot be
/// told.
fn dot_git_is_file(dot_git: &Path) -> Option<bool> {
    if let Err(err) = fs::symlink_metadata(dot_git) {
        return matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory).then_some(false);
    }
    let meta = fs::metadata(dot_git).ok()?;
    (meta.is_file() || meta.is_dir()).then_some(meta.is_file())
}

/// The first line of `file`, its trailing whitespace dropped, after `prefix`; `None` when it cannot be read, does
/// not start with `prefix`, or nothing follows it.
fn read_prefixed_line(file: &Path, prefix: &str) -> Option<String> {
    let text = fs::read_to_string(file).ok()?;
    let rest = text.split('\n').next()?.trim_end().strip_prefix(prefix)?;
    (!rest.is_empty()).then(|| rest.to_string())
}

/// `rel` against `base` as `path.resolve` does: joined, then `.` and `..` removed by name, no link followed.
fn resolve(base: &Path, rel: &str) -> PathBuf {
    let mut out = PathBuf::new();
    for part in base.join(rel).components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

fn is_existing_directory(dir: &Path) -> bool {
    fs::metadata(dir).is_ok_and(|meta| meta.is_dir())
}
