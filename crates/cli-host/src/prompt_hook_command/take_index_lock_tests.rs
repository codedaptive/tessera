mod integration {
    use super::super::take_index_lock::take_index_lock;
    use host_lock::writer::WriterLockInfo;
    use shared::test_support::TempDir;
    #[cfg(unix)]
    use std::process::{Child, Command};

    #[cfg(unix)]
    struct LiveChild(Child);
    #[cfg(unix)]
    impl Drop for LiveChild {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[test]
    fn zit_free_index_lock_has_heal_mode_and_is_released_on_drop() {
        let tmp = TempDir::new("vocab-heal-free-lock");
        let index_dir = tmp.join(".codegraph");
        std::fs::create_dir(&index_dir).unwrap();
        let pid_path = index_dir.join("writer.pid");
        let guard = take_index_lock(&tmp.path, &index_dir.join("codegraph.db")).unwrap().unwrap();
        let info: WriterLockInfo = serde_json::from_slice(&std::fs::read(&pid_path).unwrap()).unwrap();
        assert_eq!(info.mode, "vocab-heal");
        assert_eq!(info.pid, std::process::id());
        drop(guard);
        assert!(!pid_path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn zit_live_other_writer_keeps_its_record_and_prevents_lock() {
        let tmp = TempDir::new("vocab-heal-busy-lock");
        let index_dir = tmp.join(".codegraph");
        std::fs::create_dir(&index_dir).unwrap();
        let db = index_dir.join("codegraph.db");
        std::fs::write(&db, "database identity").unwrap();
        let child = LiveChild(Command::new("sleep").arg("30").spawn().unwrap());
        let pid_path = index_dir.join("writer.pid");
        let record = serde_json::json!({"pid": child.0.id(), "mode": "sync", "startedAt": 1});
        let original = serde_json::to_vec(&record).unwrap();
        std::fs::write(&pid_path, &original).unwrap();
        assert!(take_index_lock(&tmp.path, &db).unwrap().is_none());
        assert_eq!(std::fs::read(&pid_path).unwrap(), original);
    }
}
