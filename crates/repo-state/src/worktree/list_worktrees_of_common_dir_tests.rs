use std::path::PathBuf;

use super::list_worktrees_of_common_dir;
use crate::git::fake_vcs::FakeVcs;
use crate::git::temp_dir;
use crate::{Revision, SiblingWorkingCopy, VcsError};

/// (case, shared_store's answer, the listing, expected result, how many of the two questions were asked)
type Row =
    (&'static str, Result<PathBuf, VcsError>, Result<Vec<SiblingWorkingCopy>, VcsError>, Option<Vec<PathBuf>>, usize);

#[test]
fn lists_only_when_the_common_dir_is_its_own_store() {
    let dir = temp_dir("worktrees-of-common-dir");
    std::fs::create_dir_all(dir.join("repo/.git")).unwrap();
    std::fs::create_dir_all(dir.join("outer/.git")).unwrap();
    std::os::unix::fs::symlink(dir.join("repo/.git"), dir.join("store-link")).unwrap();
    let common_dir = dir.join("repo/.git");
    let copies = vec![
        SiblingWorkingCopy { root: dir.join("store-link"), revision: Some(Revision("1111aaaa".into())) },
        SiblingWorkingCopy { root: dir.join("repo/../pruned"), revision: None },
    ];
    let rows: [Row; 4] = [
        (
            "store answers itself, spelled through a link",
            Ok(dir.join("store-link")),
            Ok(copies),
            Some(vec![dir.join("store-link"), dir.join("repo/../pruned")]),
            2,
        ),
        ("store answers another repository", Ok(dir.join("outer/.git")), Ok(vec![]), None, 1),
        ("store question fails", Err(VcsError::NotAWorkingCopy), Ok(vec![]), None, 1),
        ("listing fails", Ok(dir.join("repo/.git")), Err(VcsError::Failed("denied".into())), None, 2),
    ];
    for (case, store, listing, expected, asked) in rows {
        let vcs = FakeVcs {
            shared_store: Box::new(move |_| store.clone()),
            sibling_working_copies: Box::new(move |_| listing.clone()),
            ..FakeVcs::default()
        };
        assert_eq!(list_worktrees_of_common_dir(&vcs, &common_dir), expected, "{case}");
        let calls = [("shared_store", common_dir.clone()), ("sibling_working_copies", common_dir.clone())];
        assert_eq!(*vcs.calls.borrow(), calls[..asked].to_vec(), "{case}");
    }
}
