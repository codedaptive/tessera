use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::watch_paths::watch_paths;

const OWN: &str = "/repo/.git/worktrees/x";
const SHARED: &str = "/repo/.git";
const BRANCH: &str = "refs/heads/wo/server/x";

#[test]
fn zut_watch_paths_keeps_existing_head_packed_refs_and_branch_ref() {
    let all = HashSet::from([
        Path::new("/repo/.git/worktrees/x/HEAD"),
        Path::new("/repo/.git/packed-refs"),
        Path::new("/repo/.git/refs"),
        Path::new("/repo/.git/refs/heads"),
        Path::new("/repo/.git/refs/heads/wo"),
    ]);
    let no_packed: HashSet<&Path> =
        all.iter().copied().filter(|path| *path != Path::new("/repo/.git/packed-refs")).collect();
    let (own, shared) = (Some(Path::new(OWN)), Some(Path::new(SHARED)));
    let cases: [(&str, Option<&Path>, Option<&Path>, Option<&str>, &HashSet<&Path>, Vec<&str>); 4] = [
        (
            "linked worktree, all present",
            own,
            shared,
            Some(BRANCH),
            &all,
            vec!["/repo/.git/worktrees/x/HEAD", "/repo/.git/packed-refs", "/repo/.git/refs/heads/wo"],
        ),
        ("no stores", None, None, Some(BRANCH), &all, vec![]),
        (
            "missing packed-refs",
            own,
            shared,
            Some(BRANCH),
            &no_packed,
            vec!["/repo/.git/worktrees/x/HEAD", "/repo/.git/refs/heads/wo"],
        ),
        ("no branch", own, shared, None, &all, vec!["/repo/.git/worktrees/x/HEAD", "/repo/.git/packed-refs"]),
    ];
    for (name, own, shared, branch, existing, expected) in cases {
        let expected: Vec<PathBuf> = expected.into_iter().map(PathBuf::from).collect();
        assert_eq!(watch_paths(own, shared, branch, &|path| existing.contains(path)), expected, "{name}");
    }
}
