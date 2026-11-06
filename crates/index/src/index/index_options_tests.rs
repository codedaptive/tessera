use super::IndexOptions;
use ::source_files::ScanConfig;
use ::repo_state::git::fake_git::not_a_repository;
use ::repo_state::git::fake_git::FakeGit;

#[test]
fn the_default_leaves_scan_policy_to_the_entry_point_with_resolution() {
    let options = IndexOptions::default();
    assert_eq!(options.scan, None);
    assert_eq!(
        (
            options.threads,
            options.window,
            options.files_per_batch,
            options.resolve_batch
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(options.indexed_at, None);
    assert!(options.resolve && options.git.is_none());
}

#[test]
fn cloning_for_a_scan_snapshot_keeps_every_non_scan_option_and_git_identity() {
    let git = FakeGit::new(|_, _| not_a_repository());
    let options = IndexOptions {
        scan: None,
        threads: 2,
        window: 3,
        files_per_batch: 4,
        indexed_at: Some(77),
        resolve: false,
        resolve_batch: 5,
        git: Some(&git),
    };
    let snapshot = IndexOptions {
        scan: Some(ScanConfig {
            exclude: vec!["generated/".into()],
            ..ScanConfig::default()
        }),
        ..options.clone()
    };
    assert_eq!(snapshot.threads, 2);
    assert_eq!(snapshot.window, 3);
    assert_eq!(snapshot.files_per_batch, 4);
    assert_eq!(snapshot.indexed_at, Some(77));
    assert!(!snapshot.resolve);
    assert_eq!(snapshot.resolve_batch, 5);
    assert!(std::ptr::eq(snapshot.git.unwrap(), options.git.unwrap()));
    assert!(options.scan.is_none(), "materializing a snapshot does not replace caller intent");
    let mut cloned = snapshot.clone();
    cloned.scan.as_mut().unwrap().exclude.clear();
    assert_eq!(snapshot.scan.as_ref().unwrap().exclude, ["generated/"]);
}
