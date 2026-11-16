use super::builder_test_support::{has_node, indexed_repo, service, write, OtherProcess};
use super::caught_up::caught_up;
use super::hold_root::hold_root;
use super::sync_root::sync_root;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn rit_a_held_root_syncs_as_a_job_and_answers_the_files_changed() {
        let root = indexed_repo("sync-root-repo");
        let (service, recorded) = service("sync-root");
        let key = root.to_string_lossy().into_owned();
        hold_root(&service.shared, &root);
        caught_up(&service.shared, &key);
        write(&root, "src/b.rs", "pub fn b() {}\n");
        assert_eq!(sync_root(&service.shared, &key), Ok(1));
        assert!(has_node(&root, "src/b.rs", "b"));
        assert!(recorded.jobs.all().iter().any(|l| l.ends_with(&format!("job end sync {key} ok"))));
    }

    #[test]
    fn rit_a_root_not_held_is_an_error_and_one_another_process_writes_answers_zero() {
        let root = indexed_repo("sync-root-foreign-repo");
        let (service, recorded) = service("sync-root-unheld");
        // S-139 distinguishes a root that is not held.
        assert_eq!(
            sync_root(&service.shared, "/nowhere"),
            Err(WatchSyncError::NotHeld("/nowhere is not held by the index builder".into()))
        );
        let other = OtherProcess::start();
        other.holds(&root, WRITER_LOCK_FILE);
        hold_root(&service.shared, &root);
        assert_eq!(sync_root(&service.shared, &root.to_string_lossy()), Ok(0));
        assert!(recorded.jobs.all().iter().all(|l| !l.contains("job start sync")), "that process syncs it");
    }
}
