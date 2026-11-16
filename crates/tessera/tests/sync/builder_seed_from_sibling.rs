//! Tests of `seed_from_sibling`: unit cases.

use std::{collections::BTreeMap, path::Path};
use repo_state::git::temp_dir;
use store::{location::{code_graph_dir, database_path}, Store};
use ::builder::seed::{seed_from_sibling, SeedError};

fn snapshot(dir: &Path) -> BTreeMap<std::ffi::OsString, Vec<u8>> {
    std::fs::read_dir(dir).unwrap().map(|entry| {
        let entry = entry.unwrap();
        (entry.file_name(), std::fs::read(entry.path()).unwrap())
    }).collect()
}

#[test]
fn rit_s124_seed_rejects_indexed_target_without_changing_any_target_files() {
    let root = temp_dir("seed-target-taken");
    let source = root.join("source");
    let target = root.join("target");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&target).unwrap();
    for path in [&source, &target] {
        let store = Store::open_writer(&database_path(path)).unwrap();
        store.set_metadata("fixture", "value", 1).unwrap();
    }
    let dir = code_graph_dir(&target);
    std::fs::write(dir.join("foreign"), b"foreign").unwrap();
    let before = snapshot(&dir);
    assert_eq!(seed_from_sibling(&target, &source, None), Err(SeedError::TargetTaken(target.clone())));
    assert_eq!(snapshot(&dir), before);
}

#[test]
fn rit_s124_seed_failure_keeps_preexisting_target_files() {
    let root = temp_dir("seed-failure-existing");
    let source = root.join("source");
    let target = root.join("target");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&target).unwrap();
    let source_db = database_path(&source);
    std::fs::create_dir_all(source_db.parent().unwrap()).unwrap();
    std::fs::write(source_db, b"not a database").unwrap();
    let dir = code_graph_dir(&target);
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join(".gitignore"), b"user ignore").unwrap();
    std::fs::write(dir.join("foreign"), b"foreign").unwrap();
    let before = snapshot(&dir);
    assert!(seed_from_sibling(&target, &source, None).is_err());
    assert_eq!(snapshot(&dir), before);
}

#[test]
fn rit_s124_seed_failure_removes_new_empty_data_directory() {
    let root = temp_dir("seed-failure-new");
    let source = root.join("source");
    let target = root.join("target");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&target).unwrap();
    let source_db = database_path(&source);
    std::fs::create_dir_all(source_db.parent().unwrap()).unwrap();
    std::fs::write(source_db, b"not a database").unwrap();
    assert!(seed_from_sibling(&target, &source, None).is_err());
    assert!(!code_graph_dir(&target).exists());
}
