//! Test support for the hook tests: git answering as a repository whose top level is `toplevel`, hooks in `hooks`.

use std::path::{Path, PathBuf};

use ::repo_state::git::fake_git::not_a_repository;
use ::repo_state::git::fake_git::FakeGit;
use ::repo_state::GitAnswer;

/// git for a work tree at `toplevel` whose hooks folder `--git-path hooks` reports as `hooks` (as git prints it:
/// relative to the cwd unless absolute).
pub(super) fn repo_git(toplevel: PathBuf, hooks: &str) -> FakeGit<impl Fn(&Path, &[&str]) -> GitAnswer> {
    let hooks = hooks.to_string();
    FakeGit::new(move |cwd: &Path, args: &[&str]| {
        if !cwd.starts_with(&toplevel) {
            return not_a_repository();
        }
        match args {
            ["rev-parse", "--git-path", "hooks"] => GitAnswer::Ok(hooks.clone()),
            ["rev-parse", "--show-toplevel"] => GitAnswer::Ok(toplevel.display().to_string()),
            ["rev-parse", "--is-inside-work-tree"] => GitAnswer::Ok("true".into()),
            _ => GitAnswer::Unavailable,
        }
    })
}

/// A fake whose working-copy root is `toplevel`.
pub(super) fn repo_vcs(toplevel: PathBuf) -> ::repo_state::git::fake_vcs::FakeVcs {
    ::repo_state::git::fake_vcs::FakeVcs {
        working_copy_root: Box::new(move |cwd| {
            if cwd.starts_with(&toplevel) {
                Ok(toplevel.clone())
            } else {
                Err(::repo_state::VcsError::NotAWorkingCopy)
            }
        }),
        ..::repo_state::git::fake_vcs::FakeVcs::default()
    }
}

/// The hook file's text.
pub(super) fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}
