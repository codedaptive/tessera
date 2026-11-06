//! Test-only fixtures shared by the lanes' unit tests: a temporary directory removed on drop, and real git
//! repositories inside it. Real `git` because the anchor, the hook and the worktree logic are defined by what git
//! answers. Moved from src/server/test_repo.rs with src/shared/git; the server lane repoints to this one. Several
//! small helpers in one test-only file on purpose (charter rule 1 counts source files; test fixtures stay together).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub use super::test_support::TempDir;

/// Runs git in `cwd` with a fixed identity and no signing, so a commit never depends on the developer's config.
/// The repository-redirecting variables are removed so an inherited GIT_DIR cannot point it elsewhere.
pub fn git(cwd: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(cwd)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?} failed in {}", cwd.display());
}

/// A git repository at `dir` with one commit holding `src/deep/sub/leaf.ts` and `README.md`.
pub fn init_repo(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir.join("src/deep/sub")).expect("mkdir");
    std::fs::write(dir.join("README.md"), "# fixture\n").expect("write");
    std::fs::write(dir.join("src/deep/sub/leaf.ts"), "export const leaf = 1;\n").expect("write");
    git(dir, &["init", "-q"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "init"]);
    dir.to_path_buf()
}

/// A linked worktree of `repo` at `at`, on a new branch named after the directory.
pub fn add_worktree(repo: &Path, at: &Path) {
    let branch = at
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("wt")
        .to_string();
    git(
        repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &branch,
            at.to_str().expect("utf-8 path"),
        ],
    );
}
