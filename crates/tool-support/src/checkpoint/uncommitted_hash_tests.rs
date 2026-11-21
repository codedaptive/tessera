use super::uncommitted_hash::uncommitted_hash;
use ::vcs::PathContent;

#[test]
fn zut_hash_sorts_all_content_kinds() {
    let entries = vec![
        ("c.rs".into(), PathContent::Folder),
        ("b.rs".into(), PathContent::Missing),
        (
            "a.rs".into(),
            PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
        ),
    ];
    // Input: a.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nb.rs\00000000000000000000000000000000000000000\nc.rs\0submodule\n
    assert_eq!(
        uncommitted_hash(&entries),
        "485e10a144d9332a442f9edf889694e8bad0955da6371f5e4236bd29f534a4df"
    );
}

#[test]
fn zut_hash_sorts_paths_by_utf16_not_utf8() {
    let entries = vec![
        ("～".into(), PathContent::Missing),
        (
            "😀".into(),
            PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
        ),
    ];
    // Input: 😀\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n～\00000000000000000000000000000000000000000\n
    assert_eq!(
        uncommitted_hash(&entries),
        "231816858547ca72615a41e6e8a3b047f3510ca31fd53eef64f3d30ed5d06dcd"
    );
}

#[test]
fn zut_hash_single_entry() {
    let entries = vec![(
        "a.rs".into(),
        PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
    )];
    // Input: a.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
    assert_eq!(
        uncommitted_hash(&entries),
        "d454b28f6ed64468904d35027448f6c0f4fb12a9fa20c7bd0b3f1b9c7af068cf"
    );
}
