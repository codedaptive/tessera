//! Tests of `install_seed`: unit cases at the top level, integration cases in `mod integration` (S-124).

mod integration {
    use std::path::Path;

    use host_lock::writer::{writer_pid_path, WRITER_LOCK_FILE};
    use repo_state::git::temp_dir;
    use store::location::{code_graph_dir, database_path};
    use store::Store;

    use super::super::install_seed::install_seed;
    use super::super::live_holder::LiveHolder;
    use super::super::seed_files::SeedFiles;
    use super::super::{SeedError, SEED_NONCE_KEY};

    /// A seed of `target` whose staged copy is a closed index database; the source's data folder is empty.
    fn seed_files(dir: &Path, target: &Path) -> SeedFiles {
        let source_dir = dir.join("source/.codegraph");
        std::fs::create_dir_all(&source_dir).unwrap();
        let data = code_graph_dir(target);
        std::fs::create_dir_all(&data).unwrap();
        let staged = data.join("tessera.db.seed-1-00.tmp");
        drop(Store::open_writer(&staged).unwrap());
        SeedFiles {
            target: target.to_path_buf(),
            source_dir,
            dir: data,
            db: database_path(target),
            staged,
            gitignore: None,
            wal: None,
            cleaned: false,
        }
    }

    #[test]
    fn a_target_lock_a_live_other_process_holds_is_target_locked_and_installs_nothing() {
        let dir = temp_dir("install-live-other");
        let target = dir.join("target");
        let mut files = seed_files(&dir, &target);
        let holder = LiveHolder::start();
        let record = holder.holds_writer_lock(&target);
        assert_eq!(install_seed(&mut files), Err(SeedError::TargetLocked(target.clone())));
        assert!(!files.db.exists(), "no database is installed under another holder's lock");
        assert_eq!(std::fs::read(writer_pid_path(&target, WRITER_LOCK_FILE)).unwrap(), record);
    }

    #[test]
    fn a_successful_install_puts_the_stamped_copy_in_place_and_releases_the_target_lock() {
        let dir = temp_dir("install-success");
        let target = dir.join("target");
        let mut files = seed_files(&dir, &target);
        let nonce = install_seed(&mut files).unwrap();
        assert!(!writer_pid_path(&target, WRITER_LOCK_FILE).exists(), "the target's writer lock is released");
        assert!(!files.staged.exists(), "the staged name is gone: the database has one name");
        let installed = Store::open_reader(&files.db).unwrap();
        assert_eq!(installed.metadata(SEED_NONCE_KEY).unwrap().as_deref(), Some(nonce.as_str()));
    }
}
