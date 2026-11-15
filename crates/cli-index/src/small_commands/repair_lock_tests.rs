mod integration {
    use super::super::lock_repair::LockRepair;
    use super::super::repair_lock::repair_lock;
    use ::shared::test_support::TempDir;

    #[test]
    fn rit_absent_lock_returns_none() {
        let tmp = TempDir::new("repair-absent");
        assert_eq!(repair_lock(&tmp.path).unwrap(), LockRepair::None { lock_path: tmp.join(".codegraph/codegraph.lock") });
    }

    #[test]
    fn rit_stale_lock_is_removed() {
        let tmp = TempDir::new("repair-stale");
        std::fs::create_dir_all(tmp.join(".codegraph")).unwrap();
        let lock = tmp.join(".codegraph/codegraph.lock");
        std::fs::write(&lock, "stale\n").unwrap();
        assert_eq!(repair_lock(&tmp.path).unwrap(), LockRepair::Removed { lock_path: lock.clone() });
        assert!(!lock.exists());
    }

    #[test]
    fn rit_live_process_holds_lock() {
        let tmp = TempDir::new("repair-live");
        std::fs::create_dir_all(tmp.join(".codegraph")).unwrap();
        let lock = tmp.join(".codegraph/codegraph.lock");
        let pid = std::process::id();
        let raw = format!("{pid}\n");
        std::fs::write(&lock, &raw).unwrap();
        assert_eq!(repair_lock(&tmp.path).unwrap(), LockRepair::Held { lock_path: lock.clone(), pid, message: format!("{} is held by a live process (pid {pid}); nothing removed.", lock.display()) });
        assert_eq!(std::fs::read_to_string(lock).unwrap(), raw);
    }

    #[test]
    fn rit_foreign_mode_less_record_of_a_fork_index_is_removed() {
        // The fork's FileLock stamps the fork's `codegraph.db`, the identity the copied-index rule reads; a
        // one-link file there is that index. Its record names another root and other ids: a copied lock.
        let tmp = TempDir::new("repair-foreign");
        std::fs::create_dir_all(tmp.join(".codegraph")).unwrap();
        std::fs::write(tmp.join(".codegraph/codegraph.db"), "").unwrap();
        let lock = tmp.join(".codegraph/codegraph.lock");
        let pid = std::process::id();
        std::fs::write(&lock, format!("{pid}\n{{\"pid\":{pid},\"root\":\"/elsewhere\",\"dirId\":\"different-dir\",\"dbId\":\"different-db\"}}\n")).unwrap();
        assert_eq!(repair_lock(&tmp.path).unwrap(), LockRepair::Removed { lock_path: lock.clone() });
        assert!(!lock.exists());
    }

    #[test]
    fn rit_unstamped_mode_less_record_defers_to_live_pid() {
        let tmp = TempDir::new("repair-unstamped");
        std::fs::create_dir_all(tmp.join(".codegraph")).unwrap();
        let lock = tmp.join(".codegraph/codegraph.lock");
        let pid = std::process::id();
        let raw = format!("{pid}\n{{\"pid\":{pid}}}\n");
        std::fs::write(&lock, &raw).unwrap();
        assert_eq!(repair_lock(&tmp.path).unwrap(), LockRepair::Held { lock_path: lock.clone(), pid, message: format!("{} is held by a live process (pid {pid}); nothing removed.", lock.display()) });
        assert_eq!(std::fs::read_to_string(lock).unwrap(), raw);
    }

    #[test]
    fn rit_directory_in_place_of_lock_returns_error() {
        let tmp = TempDir::new("repair-directory");
        std::fs::create_dir_all(tmp.join(".codegraph/codegraph.lock")).unwrap();
        assert!(repair_lock(&tmp.path).is_err());
    }
}
