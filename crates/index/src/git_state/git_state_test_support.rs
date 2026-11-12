//! Fixtures for the git state tests: a store and a fake version-control system.

use ::repo_state::git::fake_git::temp_dir;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::git::test_dir::TestDir;
use ::repo_state::{Revision, VcsError};
use ::store::Store;

pub(super) fn store(name: &str) -> (TestDir, Store) {
    let dir = temp_dir(name);
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    (dir, store)
}

pub(super) fn git(head: &'static str, paths: Option<&'static [&'static str]>) -> FakeVcs {
    FakeVcs {
        revision: Box::new(move |_| paths.map(|_| Revision(head.into())).ok_or(VcsError::Unavailable)),
        dirty_paths: Box::new(move |_| {
            paths.map(|paths| paths.iter().map(|path| (*path).to_string()).collect()).ok_or(VcsError::Unavailable)
        }),
        ..FakeVcs::default()
    }
}
