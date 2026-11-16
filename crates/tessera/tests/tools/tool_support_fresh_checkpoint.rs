use ::tool_support::checkpoint::fresh_checkpoint;
use ::tool_support::project::test_project::TestProject;
use ::server_core::protocol::{FreshSync, FreshSyncError};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

mod integration {
    use super::*;

    #[derive(Default)]
    struct RecordingSync(Mutex<Vec<PathBuf>>);

    impl FreshSync for RecordingSync {
        fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
            self.0.lock().unwrap().push(root.to_path_buf());
            std::fs::remove_file(root.join("pending.rs")).unwrap();
            Ok(1)
        }
    }

    #[test]
    fn rit_fresh_checkpoint_syncs_pending_root_and_remeasures() {
        let project = TestProject::new("fresh-checkpoint-sync", &[], false);
        std::fs::write(project.root().join("pending.rs"), "fn pending() {}\n").unwrap();
        let sync = RecordingSync::default();

        let checkpoint = fresh_checkpoint(&project.open(), Some(&sync));

        assert_eq!(*sync.0.lock().unwrap(), vec![project.root().to_path_buf()]);
        assert_eq!(checkpoint.pending, Some(0));
        assert!(checkpoint.fresh);
        assert_eq!(checkpoint.sync_error, None);
    }

    #[test]
    fn rit_fresh_checkpoint_without_sync_reports_read_only_pending() {
        let project = TestProject::new("fresh-checkpoint-read-only", &[], false);
        std::fs::write(project.root().join("pending.rs"), "fn pending() {}\n").unwrap();

        let checkpoint = fresh_checkpoint(&project.open(), None);

        assert_eq!(checkpoint.pending, Some(1));
        assert!(!checkpoint.fresh);
        assert_eq!(checkpoint.sync_error.as_deref(), Some("this session holds the index read-only"));
    }

    #[test]
    fn rit_fresh_checkpoint_does_not_sync_when_nothing_is_pending() {
        let project = TestProject::new("fresh-checkpoint-empty", &[], false);
        let sync = RecordingSync::default();

        let checkpoint = fresh_checkpoint(&project.open(), Some(&sync));

        assert!(sync.0.lock().unwrap().is_empty());
        assert_eq!(checkpoint.pending, Some(0));
        assert!(checkpoint.fresh);
    }
}
