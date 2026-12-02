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
