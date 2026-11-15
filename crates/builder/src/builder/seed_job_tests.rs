mod integration {
    #[test]
    fn zit_seed_job_refuses_a_source_fenced_for_removal_before_copying() {
        use super::super::builder_test_support::idle_shared;
        use super::super::seed_job::seed_job;
        use super::super::FenceKind;
        use crate::{JobKind, QueuedJob};
        use ::repo_state::git::temp_dir;
        use ::watch_sync::WatchSyncError;

        let source_dir = temp_dir("seed-job-production-fenced-source");
        let source = std::fs::canonicalize(&*source_dir).unwrap().to_string_lossy().into_owned();
        let (shared, recorded) = idle_shared("seed-job-production-fenced-source");
        let job = QueuedJob {
            id: "seed".into(),
            kind: JobKind::Seed,
            root: "/t".into(),
            paths: vec![],
            also_roots: vec![source.clone()],
            attempt: 0,
            not_before_ms: 0,
        };
        {
            let mut state = shared.lock();
            state.building.insert("/t".into());
            state.fences.fence(&source, FenceKind::Release, None).unwrap();
        }
        let result = seed_job(&shared, &job);
        shared.lock().fences.release_all();
        assert_eq!(result, Err(WatchSyncError::Failed(format!("the index of {source} is being removed"))));
        assert_eq!(recorded.logs.all(), vec![format!("Could not seed /t from {source}: the index of {source} is being removed")]);
        let state = shared.lock();
        assert!(!state.building.contains("/t"));
        assert!(state.failed_builds.is_empty());
    }
}
