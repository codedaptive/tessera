use std::path::PathBuf;

use super::KitRepo;

#[test]
fn carries_the_repository_name_release_and_path() {
    let repo = KitRepo {
        name: "QueueKit".into(),
        release: "v1.2.3".into(),
        path: PathBuf::from("/kits/queue"),
    };

    assert_eq!(repo.name, "QueueKit");
    assert_eq!(repo.release, "v1.2.3");
    assert_eq!(repo.path, PathBuf::from("/kits/queue"));
}
