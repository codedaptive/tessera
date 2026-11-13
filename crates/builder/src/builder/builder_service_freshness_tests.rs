use super::builder_test_support::{caught_up_or_hang, indexed_repo, service, settle};
use super::hold_root::hold_root;

mod integration {
    use super::*;

    #[test]
    fn a_held_root_has_a_state_by_any_spelling_and_one_not_held_none() {
        let root = indexed_repo("service-freshness-repo");
        let (service, recorded) = service("service-freshness");
        assert_eq!(service.freshness(&root), None);
        hold_root(&service.shared, &root);
        caught_up_or_hang(&service.shared, &root.to_string_lossy());
        // The fixture's own file events may still be syncing; wait on their jobs rather than race them.
        settle(&service, &recorded.jobs, &root);
        let state = service.freshness(&root.join("src").join("..")).expect("held");
        assert_eq!(state.root, root.to_string_lossy());
        assert!(state.watching && state.pending_files.is_empty() && state.degraded_reason.is_none());
    }
}
