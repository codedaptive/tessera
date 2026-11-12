//! Test support for the hook tests: a `FakeVcs` whose working-copy root is `toplevel` (`repo_vcs`), and `read` for
//! a hook file's text.

use std::path::{Path, PathBuf};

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
