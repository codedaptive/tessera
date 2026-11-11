mod integration {
    use super::super::super::builder_test_support::{idle_shared, indexed_repo, service_with};
    use super::super::super::caught_up::caught_up;
    use super::super::super::hold_root::hold_root;
    use super::super::super::root_key::root_key;
    use super::super::truncate_wal_step::truncate_wal_step;
    use super::super::StepOutcome;

    #[test]
    fn an_unheld_root_is_a_failed_step_naming_it() {
        let (shared, _) = idle_shared("truncate-unheld");
        assert_eq!(
            truncate_wal_step(&shared, "/x/r"),
            StepOutcome::Failed("/x/r is not held for writing by the index builder".into())
        );
    }

    #[test]
    fn a_held_owned_caught_up_root_is_checkpointed() {
        let repo = indexed_repo("truncate-held-repo");
        let (service, _) = service_with("truncate-held", |_| {});
        let key = root_key(&repo);
        hold_root(&service.shared, &repo);
        caught_up(&service.shared, &key);
        assert_eq!(truncate_wal_step(&service.shared, &key), StepOutcome::Done("TRUNCATE checkpoint ran".into()));
    }
}
