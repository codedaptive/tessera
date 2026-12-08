//! Tests of `judged_worktree`: real folders and `.git` entries in a temp folder.

use std::fs;
use std::path::Path;

use repo_state::git::temp_dir;
use repo_state::GitVcs;

use super::judged_worktree::judged_worktree;
use super::{RegisteredProject, PROJECT_FLAG_PINNED, PROJECT_FLAG_SEEDED};

struct Row {
    name: &'static str,
    /// `.git` entries to make, relative to the temp folder: (path, is a directory).
    git_entries: &'static [(&'static str, bool)],
    /// The registered root, relative to the temp folder (made as a folder).
    root: &'static str,
    flags: u32,
    /// The judged worktree, relative to the temp folder.
    want: &'static str,
}

const ROWS: &[Row] = &[
    Row { name: "seeded root is itself", git_entries: &[("repo/.git", true)], root: "repo/sub", flags: PROJECT_FLAG_SEEDED, want: "repo/sub" },
    Row { name: "root with a .git file", git_entries: &[("wt/.git", false)], root: "wt", flags: 0, want: "wt" },
    Row { name: "pinned folder inside a checkout", git_entries: &[("repo/.git", true)], root: "repo/a/b", flags: PROJECT_FLAG_PINNED, want: "repo" },
    Row { name: "no .git at or above the root", git_entries: &[], root: "plain/dir", flags: 0, want: "plain/dir" },
];

fn record(root: &Path, flags: u32) -> RegisteredProject {
    RegisteredProject {
        root: root.to_string_lossy().into_owned(),
        common_dir: None,
        flags,
        registered_at: "2001-02-03T04:05:06Z".into(),
        seed_nonce: None,
    }
}

#[test]
fn judged_worktree_rows() {
    for row in ROWS {
        let tree = temp_dir("judged-worktree");
        let base: &Path = &tree;
        fs::create_dir_all(base.join(row.root)).unwrap();
        for (entry, is_dir) in row.git_entries {
            if *is_dir {
                fs::create_dir_all(base.join(entry)).unwrap();
            } else {
                fs::write(base.join(entry), "gitdir: /nowhere\n").unwrap();
            }
        }
        assert_eq!(
            judged_worktree(&GitVcs::default(), &record(&base.join(row.root), row.flags)),
            base.join(row.want),
            "{}",
            row.name
        );
    }
}
