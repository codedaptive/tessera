//! Test support: a `Git` that answers from a closure, so the logic over git's answers runs without a repository.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use super::{Git, GitAnswer};

/// Answers each call with `answer(cwd, args)` and records the calls it was asked.
pub(crate) struct FakeGit<F: Fn(&Path, &[&str]) -> GitAnswer> {
    answer: F,
    pub(crate) calls: RefCell<Vec<(PathBuf, Vec<String>)>>,
}

impl<F: Fn(&Path, &[&str]) -> GitAnswer> FakeGit<F> {
    pub(crate) fn new(answer: F) -> Self {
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
pub(crate) fn not_a_repository() -> GitAnswer {
    GitAnswer::Exit { status: Some(128), stderr: "fatal: not a git repository (or any of the parent directories): .git\n".into() }
}

/// A fresh empty temp folder for one test, canonical (macOS temp folders sit behind a symlink).
pub(crate) fn temp_dir(name: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("tessera-sync-unit-{}-{name}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(&dir).unwrap()
}
