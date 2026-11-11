use std::sync::Arc;

use super::builder_test_support::{idle_shared, indexed_repo, service, LIMIT};
use super::caught_up::caught_up;
use super::finish_job::finish_job;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::release_root::release_root;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::try_acquire_writer_lock;
use ::host_lock::writer::WriterAcquire;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path;
use ::store::Store;
use crate::JobKind;

mod integration {
    use super::*;

    #[test]
    fn release_frees_the_writer_slot_and_the_hold_and_a_hold_after_it_works_again() {
        let root = indexed_repo("release-root-repo");
        let (service, _) = service("release-root");
        let key = root.to_string_lossy().into_owned();
        assert_eq!(hold_root(&service.shared, &root), HoldResult::Held);
        caught_up(&service.shared, &key);
        release_root(&service.shared, &key);
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
        assert!(service.shared.lock().holds.is_empty());
        assert_eq!(service.freshness(&root), None);
        assert_eq!(hold_root(&service.shared, &root), HoldResult::Held);
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
    }

    #[test]
    fn a_release_waits_out_the_job_running_on_the_root_and_frees_writer_pid_before_the_hold_goes() {
        let root = indexed_repo("release-root-running-repo");
        let (shared, _) = idle_shared("release-root-running");
        let key = root.to_string_lossy().into_owned();
        let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
        assert!(matches!(taken, WriterAcquire::Acquired { .. }));
        let mut hold = Hold::opening(1);
        hold.phase = HoldPhase::Held;
        hold.owner = true;
        hold.store = Some(Arc::new(Store::open_writer(&database_path(&root)).unwrap()));
        let job = {
            let mut state = shared.lock();
            state.holds.insert(key.clone(), hold);
            state.queue.enqueue(JobKind::Sync, &key, &[]).unwrap();
            state.queue.lease().unwrap()
        };
        let releasing = {
            let (shared, key) = (shared.clone(), key.clone());
            std::thread::spawn(move || release_root(&shared, &key))
        };
        let mut state = shared.lock();
        while !state.holds[&key].closed {
            state = shared.wait(state, LIMIT);
        }
        // Closed, and waiting for the job: it cannot return while the job runs.
        assert!(!releasing.is_finished());
        assert!(state.holds[&key].store.is_some(), "the index stays open for the job");
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
        let _ = finish_job(&mut state, &job, Ok(None));
        drop(state);
        shared.notify();
        releasing.join().unwrap();
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
        assert!(shared.lock().holds.is_empty());
    }

    #[test]
    fn a_root_not_held_is_released_at_once() {
        let (service, recorded) = service("release-root-unheld");
        release_root(&service.shared, "/nowhere");
        assert!(recorded.jobs.all().is_empty());
    }
}
