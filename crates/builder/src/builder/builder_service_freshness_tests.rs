use super::builder_test_support::{indexed_repo, service};
use super::caught_up::caught_up;
use super::hold_root::hold_root;

mod integration {
    use super::*;

    #[test]
    fn a_held_root_has_a_state_by_any_spelling_and_one_not_held_none() {
        let root = indexed_repo("service-freshness-repo");
        let (service, _) = service("service-freshness");
        assert_eq!(service.freshness(&root), None);
        hold_root(&service.shared, &root);
        caught_up(&service.shared, &root.to_string_lossy());
        let state = service.freshness(&root.join("src").join("..")).expect("held");
        assert_eq!(state.root, root.to_string_lossy());
        assert!(state.watching && state.pending_files.is_empty() && state.degraded_reason.is_none());
    }
}
