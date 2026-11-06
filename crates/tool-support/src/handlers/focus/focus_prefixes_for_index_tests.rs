use super::focus_prefixes_for_index::focus_prefixes_for_index;
use crate::shared::test_support::TempDir;

fn entries(values: &[&str]) -> Vec<String> {
    values.iter().map(|s| s.to_string()).collect()
}

#[test]
fn maps_no_focus_union_and_disjoint_or_ancestor_directories() {
    let dir = TempDir::new("focus-prefixes");
    std::fs::create_dir(dir.path.join(".git")).unwrap();
    std::fs::create_dir_all(dir.path.join("sub/inner")).unwrap();
    assert_eq!(focus_prefixes_for_index(&dir.path, &[]), None);
    assert_eq!(
        focus_prefixes_for_index(&dir.path, &entries(&["src/", "lib", "src"])),
        Some(entries(&["src", "lib"]))
    );
    assert_eq!(focus_prefixes_for_index(&dir.path, &entries(&["."])), None);
    assert_eq!(
        focus_prefixes_for_index(&dir.path.join("sub"), &entries(&["src"])),
        Some(vec![])
    );
    assert_eq!(
        focus_prefixes_for_index(&dir.path.join("sub/inner"), &entries(&["sub"])),
        None
    );
    assert_eq!(
        focus_prefixes_for_index(&dir.path.join("sub"), &entries(&["sub/inner"])),
        Some(entries(&["inner"]))
    );
}

#[test]
fn a_worktree_git_file_resolves_against_its_own_root_not_its_sibling() {
    let dir = TempDir::new("focus-worktrees");
    for name in ["main", "linked"] {
        std::fs::create_dir_all(dir.path.join(name).join("sub")).unwrap();
    }
    std::fs::create_dir(dir.path.join("main/.git")).unwrap();
    std::fs::write(
        dir.path.join("linked/.git"),
        "gitdir: ../main/.git/worktrees/linked\n",
    )
    .unwrap();
    assert_eq!(
        focus_prefixes_for_index(&dir.path.join("linked/sub"), &entries(&["sub/only"])),
        Some(entries(&["only"]))
    );
    assert_eq!(
        focus_prefixes_for_index(&dir.path.join("main/sub"), &entries(&["sub/only"])),
        Some(entries(&["only"]))
    );
}

#[cfg(unix)]
#[test]
fn symlinks_and_missing_tails_are_canonicalized_and_external_links_are_dropped() {
    use std::os::unix::fs::symlink;
    let dir = TempDir::new("focus-symlink");
    std::fs::create_dir(dir.path.join(".git")).unwrap();
    std::fs::create_dir_all(dir.path.join("real")).unwrap();
    symlink(dir.path.join("real"), dir.path.join("alias")).unwrap();
    assert_eq!(
        focus_prefixes_for_index(&dir.path, &entries(&["alias/missing"])),
        Some(entries(&["real/missing"]))
    );
    assert_eq!(
        focus_prefixes_for_index(&dir.path.join("alias"), &entries(&["real/missing"])),
        Some(entries(&["missing"]))
    );
    symlink("/", dir.path.join("outside")).unwrap();
    assert_eq!(
        focus_prefixes_for_index(&dir.path, &entries(&["outside"])),
        None
    );
    assert_eq!(
        focus_prefixes_for_index(&dir.path, &entries(&["outside", "real"])),
        Some(entries(&["real"]))
    );
}
