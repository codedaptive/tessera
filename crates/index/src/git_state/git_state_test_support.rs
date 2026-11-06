//! Fixtures for the git state unit tests: a store, and a fake git with a fixed HEAD, prefix and status.

use std::path::Path;

use ::store::Store;
use ::repo_state::git::fake_git::not_a_repository;
use ::repo_state::git::fake_git::temp_dir;
use ::repo_state::git::fake_git::FakeGit;
use ::repo_state::git::test_dir::TestDir;
use ::repo_state::GitAnswer;

/// A fresh store in a temp folder.
pub(super) fn store(name: &str) -> (TestDir, Store) {
    let dir = temp_dir(name);
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    (dir, store)
}

/// A git whose HEAD is `head`, whose root prefix is `prefix` and whose `status` prints `status` (porcelain v2,
/// `-z`); with `status` `None` every call answers "not a repository".
pub(super) fn git(
    head: &'static str,
    prefix: &'static str,
    status: Option<&'static str>,
) -> FakeGit<impl Fn(&Path, &[&str]) -> GitAnswer> {
    FakeGit::new(move |_cwd: &Path, args: &[&str]| match (status, args.first().copied()) {
        (None, _) => not_a_repository(),
        (Some(_), Some("rev-parse")) if args.contains(&"HEAD") => GitAnswer::Ok(head.into()),
        (Some(_), Some("rev-parse")) => GitAnswer::Ok(prefix.into()),
        (Some(out), Some("status")) => GitAnswer::Ok(out.into()),
        _ => GitAnswer::Unavailable,
    })
}
