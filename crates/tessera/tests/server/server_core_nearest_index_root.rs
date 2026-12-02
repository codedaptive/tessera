use ::server_core::anchor::nearest_index_root;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::Store;
use std::path::Path;

fn index(root: &Path) {
    let db = database_path(root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    Store::open_writer(&db).unwrap().close().unwrap();
}
#[test]
fn rit_walks_up_to_the_nearest_schema_bearing_index_including_the_start() {
    let tmp = TempDir::new("anchor-nearest");
    let root = tmp.join("repo"); let child = root.join("child");
    std::fs::create_dir_all(&child).unwrap(); index(&root);
    assert_eq!(nearest_index_root(&child.join("src/deeper/missing.rs")), Some(root.clone()));
    index(&child);
    assert_eq!(nearest_index_root(&child), Some(child.clone()));
    assert_eq!(nearest_index_root(&child.join("src")), Some(child));
}
#[test]
fn rit_directories_empty_or_foreign_databases_do_not_capture_the_walk() {
    let tmp = TempDir::new("anchor-nearest-schema");
    let root = tmp.join("repo"); let child = root.join("child");
    std::fs::create_dir_all(&child).unwrap(); index(&root);
    let db = database_path(&child); std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    for bytes in [b"".as_slice(), b"garbage".as_slice()] {
        std::fs::write(&db, bytes).unwrap();
        assert_eq!(nearest_index_root(&child.join("src")), Some(root.clone()));
        assert_eq!(std::fs::read(&db).unwrap(), bytes);
    }
    assert_eq!(nearest_index_root(&tmp.join("unindexed")), None);
}
#[cfg(unix)]
#[test]
fn rit_a_data_folder_without_a_database_is_no_index_and_recovery_lexical_alias_keeps_its_spelling() {
    let tmp = TempDir::new("anchor-nearest-alias");
    let root = tmp.join("repo"); std::fs::create_dir_all(root.join(".codegraph")).unwrap();
    assert_eq!(nearest_index_root(&root.join("src")), None);
    index(&root);
    let link = tmp.join("alias"); std::os::unix::fs::symlink(&root, &link).unwrap();
    assert_eq!(nearest_index_root(&link.join("missing/tail")), Some(link));
}
#[cfg(unix)]
#[test]
fn rit_recovery_lexical_parent_index_wins_over_the_index_above_a_symlink_target() {
    let tmp = TempDir::new("anchor-nearest-lexical-parent");
    let target = tmp.join("target"); let project = target.join("project");
    std::fs::create_dir_all(project.join("src")).unwrap(); index(&target);
    let lexical = tmp.join("lexical"); std::fs::create_dir_all(&lexical).unwrap(); index(&lexical);
    std::os::unix::fs::symlink(&project, lexical.join("link")).unwrap();
    assert_eq!(nearest_index_root(&lexical.join("link/src")), Some(lexical));
}
