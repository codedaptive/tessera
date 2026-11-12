//! Test support: a `Git` that answers from a closure, so the logic over git's answers runs without a repository.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use super::{Git, GitAnswer};

/// Answers each call with `answer(cwd, args)` and records the calls it was asked.
/// Kept beside the Vcs entry points for callers outside sync until r24-vcs-sync-remove deletes it (S-102).
pub struct FakeGit<F: Fn(&Path, &[&str]) -> GitAnswer> {
    answer: F,
    pub calls: RefCell<Vec<(PathBuf, Vec<String>)>>,
}

impl<F: Fn(&Path, &[&str]) -> GitAnswer> FakeGit<F> {
    pub fn new(answer: F) -> Self {
        FakeGit { answer, calls: RefCell::new(Vec::new()) }
    }
}

impl<F: Fn(&Path, &[&str]) -> GitAnswer> Git for FakeGit<F> {
    fn run(&self, cwd: &Path, args: &[&str]) -> GitAnswer {
        self.calls.borrow_mut().push((cwd.to_path_buf(), args.iter().map(|a| a.to_string()).collect()));
        (self.answer)(cwd, args)
    }
}

/// git's answer outside a repository.
/// Kept beside the Vcs entry points for callers outside sync until r24-vcs-sync-remove deletes it (S-102).
pub fn not_a_repository() -> GitAnswer {
    GitAnswer::Exit { status: Some(128), stderr: "fatal: not a git repository (or any of the parent directories): .git\n".into() }
}

pub use super::temp_dir::temp_dir;
