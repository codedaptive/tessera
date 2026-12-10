//! Makes the short alias of a fixture root when the root's own path is too long.
use std::os::unix::fs::symlink;
use std::path::Path;

use super::ShortRoot;

impl ShortRoot {
    /// A symlink `s<pid>-<n>` in the checkout root pointing at `root`, or None when `root` is 80
    /// bytes or less. The done-script tests make run dirs of 76 to 83 bytes as children of the
    /// work root (the scripts' state-socket length guards), so the work root must be shorter than
    /// the run dir it holds; past 80 bytes the short alias (at most 80 bytes) stands in for it. That
    /// fits the rows of 82 and 83 bytes; done-9's rows of 76 and 77 need a work root of at most 74
    /// bytes, which the alias does not guarantee.
    pub fn new(root: &Path) -> Option<ShortRoot> {
        if root.as_os_str().len() <= 80 {
            return None;
        }
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let mut n = 0;
        loop {
            let path = checkout.join(format!("s{}-{n}", std::process::id()));
            assert!(path.as_os_str().len() <= 80, "checkout path is too long for a short fixture alias");
            match symlink(root, &path) {
                Ok(()) => break Some(ShortRoot(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(error) => panic!("could not create {}: {error}", path.display()),
            }
        }
    }
}
