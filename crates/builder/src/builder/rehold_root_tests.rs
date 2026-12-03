use super::builder_test_support::{indexed_repo, service};
use super::caught_up::caught_up;
use super::close_held_root::close_held_root;
use super::hold_phase::HoldPhase;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::rehold_root::rehold_root;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;

mod integration {
    use super::*;
    use std::path::Path;
    use std::sync::{Arc, OnceLock, Weak};
    use std::time::Duration;

    use super::super::builder_test_support::{idle_shared_with, write};
    use super::super::finish_job::finish_job;
    use super::super::run_job::run_job;
    use super::super::service_shared::ServiceShared;
    use crate::seed::discard_index_files;
    use crate::JobKind;
    use ::index::{index_repo, IndexOptions, NoSearchSink};
    use ::store::{location::database_path, Store};

    fn close_index(shared: &Arc<ServiceShared>, root: &Path) {
        assert_eq!(hold_root(shared, root), HoldResult::Opening);
        for _ in 0..2 {
            let job = shared.lock().queue.lease().unwrap();
            let outcome = run_job(shared, &job);
            assert!(outcome.is_ok());
            assert!(finish_job(&mut shared.lock(), &job, outcome).is_empty());
        }
        assert_eq!(hold_root(shared, root), HoldResult::Held);
        caught_up(shared, &root.to_string_lossy());
        assert_eq!(close_held_root(shared, root), Ok(()));
        discard_index_files(root).unwrap();
    }

    #[test]
    fn zit_a_hold_racing_the_index_layer_rehold_answers_rebuilding_and_queues_no_open() {
        let root = indexed_repo("rehold-racing-hold");
        let key = root.to_string_lossy().into_owned();
        let shared_slot: Arc<OnceLock<Weak<ServiceShared>>> = Arc::new(OnceLock::new());
        let seen = Arc::new(OnceLock::new());
        let (to_shared, to_seen, to_root, to_key) = (shared_slot.clone(), seen.clone(), root.to_path_buf(), key.clone());
        let (shared, _) = idle_shared_with("rehold-racing-hold", |options| {
            options.timing.open_wait = Duration::ZERO;
            options.env = Arc::new(move |name| {
                if name == "CODEGRAPH_NO_AUTO_SEED" && to_seen.get().is_none() {
                    if let Some(shared) = to_shared.get().and_then(Weak::upgrade) {
                        let answer = hold_root(&shared, &to_root);
                        let open = shared.lock().queue.state().waiting.iter().any(|job| job.kind == JobKind::Open && job.root == to_key);
                        assert!(to_seen.set((answer, open)).is_ok());
                    }
                }
                None
            });
        });
        close_index(&shared, &root);
        assert!(shared_slot.set(Arc::downgrade(&shared)).is_ok());
        rehold_root(&shared, &root);
        assert_eq!(seen.get(), Some(&(HoldResult::Rebuilding, false)));
    }

    #[test]
    fn zit_a_nested_root_under_an_indexed_ancestor_gets_its_own_cold_build_on_rehold() {
        let outer = indexed_repo("rehold-indexed-ancestor");
        let inner = outer.join("inner");
        write(&inner, "src/inner.rs", "pub fn inner() {}\n");
        let store = Store::open_writer(&database_path(&inner)).unwrap();
        index_repo(&inner, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        store.close().unwrap();
        let (shared, _) = idle_shared_with("rehold-nested-root", |options| options.timing.open_wait = Duration::ZERO);
        close_index(&shared, &inner);
        rehold_root(&shared, &inner);
        let state = shared.lock();
        let key = inner.to_string_lossy().into_owned();
        assert!(state.queue.state().waiting.iter().any(|job| job.kind == JobKind::ColdBuild && job.root == key));
        assert!(!state.holds.contains_key(&outer.to_string_lossy().into_owned()));
        assert_eq!(read_writer_lock(&inner, REBUILD_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
    }

    #[test]
    fn rit_a_closed_index_root_is_held_again_and_its_rebuild_lock_freed() {
        let root = indexed_repo("rehold-root-repo");
        let (service, _) = service("rehold-root");
        let key = root.to_string_lossy().into_owned();
        assert_eq!(hold_root(&service.shared, &root), HoldResult::Held);
        caught_up(&service.shared, &key);
        assert_eq!(close_held_root(&service.shared, &root), Ok(()));
        rehold_root(&service.shared, &root);
        let state = service.shared.lock();
        let hold = &state.holds[&key];
        assert_eq!((&hold.phase, hold.owner), (&HoldPhase::Held, true));
        assert!(!state.building.contains(&key));
        drop(state);
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
    }
}
