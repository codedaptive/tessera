//! Tests of `clean_up_seed_files`: unit cases.

use repo_state::git::temp_dir;
use store::location::{code_graph_dir, database_path};
use super::{clean_up_seed_files::clean_up_seed_files, seed_files::SeedFiles, OwnFile};

#[test]
fn s124_cleanup_removes_owned_files_and_keeps_foreign_files() {
    let root = temp_dir("seed-cleanup");
    let dir = code_graph_dir(&root);
    std::fs::create_dir(&dir).unwrap();
    let db = database_path(&root);
    let staged = dir.join("stage");
    let wal = dir.join("tessera.db-wal");
    let ignore = dir.join(".gitignore");
    for path in [&staged, &wal, &ignore, &dir.join("foreign")] {
        std::fs::write(path, b"owned or foreign").unwrap();
    }
    std::fs::write(dir.join("stage-wal"), b"stage wal").unwrap();
    let mut files = SeedFiles {
        target: root.to_path_buf(), source_dir: root.join("source"), dir: dir.clone(), db, staged: staged.clone(),
        gitignore: OwnFile::read(&ignore), wal: OwnFile::read(&wal), cleaned: false,
    };
    clean_up_seed_files(&mut files, true);
    assert!(!staged.exists());
    assert!(!dir.join("stage-wal").exists());
    assert!(!wal.exists());
    assert!(!ignore.exists());
    assert_eq!(std::fs::read(dir.join("foreign")).unwrap(), b"owned or foreign");
}

#[test]
fn s124_cleanup_keeps_unowned_gitignore_and_wal() {
    let root = temp_dir("seed-cleanup-foreign");
    let dir = code_graph_dir(&root);
    std::fs::create_dir(&dir).unwrap();
    let wal = dir.join("tessera.db-wal");
    let ignore = dir.join(".gitignore");
    std::fs::write(&wal, b"foreign wal").unwrap();
    std::fs::write(&ignore, b"user ignore").unwrap();
    let mut files = SeedFiles {
        target: root.to_path_buf(), source_dir: root.join("source"), dir: dir.clone(), db: database_path(&root),
        staged: dir.join("stage"), gitignore: None, wal: None, cleaned: false,
    };
    clean_up_seed_files(&mut files, true);
    assert_eq!(std::fs::read(wal).unwrap(), b"foreign wal");
    assert_eq!(std::fs::read(ignore).unwrap(), b"user ignore");
}
