use std::cell::Cell;
use std::path::{Path, PathBuf};

use super::builder_test_support::idle_shared;
use super::seed_job::seed_job_with;
use super::service_shared::ServiceShared;
use super::FenceKind;
use crate::registry::RegisterOptions;
use crate::seed::{SeedError, SeedMethod, SeedResult};
use crate::{JobKind, QueuedJob};
use ::repo_state::git::temp_dir;
use ::watch_sync::WatchSyncError;

fn job(source: Option<&str>, target: &str) -> QueuedJob {
    QueuedJob {
        id: "seed".into(), kind: JobKind::Seed, root: target.into(), paths: vec![],
        also_roots: source.into_iter().map(str::to_string).collect(), attempt: 0, not_before_ms: 0,
    }
}

fn cleared(shared: &ServiceShared, target: &str) {
    let state = shared.lock();
    assert!(!state.building.contains(target));
    assert!(state.failed_builds.is_empty());
}

mod integration {
    use super::*;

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

    #[test]
    fn zit_copy_registers_nonce_and_common_dir_logs_and_clears_building() {
        let (shared, recorded) = idle_shared("seed-job-copy");
        shared.lock().building.insert("/t".into());
        let mut registration = None;
        let result = seed_job_with(&shared, &job(Some("/s"), "/t"), |source, target, store| {
            assert_eq!(source, Path::new("/s"));
            assert_eq!(target, Path::new("/t"));
            assert!(store.is_none());
            assert!(shared.state.try_lock().is_ok(), "seed runs without the service lock");
            Ok(SeedResult { method: SeedMethod::Copy, nonce: "n1".into() })
        }, |target, options| {
            registration = Some((target.to_path_buf(), options.clone()));
            Ok(())
        }, |target| {
            assert_eq!(target, Path::new("/t"));
            Some(PathBuf::from("/common"))
        });
        assert_eq!(result, Ok(()));
        assert_eq!(registration, Some((PathBuf::from("/t"), RegisterOptions {
            seeded: true, common_dir: Some("/common".into()), seed_nonce: Some("n1".into()),
        })));
        assert_eq!(recorded.logs.all(), vec!["Seeded the index of /t from /s (copy)."]);
        cleared(&shared, "/t");
    }

    #[test]
    fn zit_clone_is_named_in_the_success_log() {
        let (shared, recorded) = idle_shared("seed-job-clone");
        let result = seed_job_with(&shared, &job(Some("/s"), "/t"), |_, _, _| {
            Ok(SeedResult { method: SeedMethod::Clone, nonce: "n1".into() })
        }, |_, _| Ok(()), |_| None);
        assert_eq!(result, Ok(()));
        assert_eq!(recorded.logs.all(), vec!["Seeded the index of /t from /s (clone)."]);
    }

    #[test]
    fn zit_seed_error_is_logged_once_without_registering_or_remembering_a_failed_build() {
        let (shared, recorded) = idle_shared("seed-job-failed");
        shared.lock().building.insert("/t".into());
        let registered = Cell::new(false);
        let result = seed_job_with(&shared, &job(Some("/s"), "/t"), |_, _, _| {
            Err(SeedError::SourceBusy("x".into()))
        }, |_, _| { registered.set(true); Ok(()) }, |_| None);
        assert_eq!(result, Err(WatchSyncError::Failed("seed source busy: x".into())));
        assert!(!registered.get());
        assert_eq!(recorded.logs.all(), vec!["Could not seed /t from /s: seed source busy: x"]);
        cleared(&shared, "/t");
    }

    #[test]
    fn zit_source_fenced_for_removal_refuses_before_seed_and_clears_building() {
        let source = temp_dir("seed-job-fenced-source");
        let source = std::fs::canonicalize(&*source).unwrap().to_string_lossy().into_owned();
        let (shared, recorded) = idle_shared("seed-job-fenced-source");
        {
            let mut state = shared.lock();
            state.building.insert("/t".into());
            state.fences.fence(&source, FenceKind::Release, None).unwrap();
        }
        let result = seed_job_with(&shared, &job(Some(&source), "/t"), |_, _, _| panic!("seed called"),
            |_, _| panic!("register called"), |_| panic!("common_dir called"));
        shared.lock().fences.release_all();
        assert_eq!(result, Err(WatchSyncError::Failed(format!("the index of {source} is being removed"))));
        let logged = format!("Could not seed /t from {source}: the index of {source} is being removed");
        assert_eq!(recorded.logs.all(), vec![logged]);
        cleared(&shared, "/t");
    }

    #[test]
    fn zit_target_fenced_for_removal_refuses_before_seed_and_clears_building() {
        let target = temp_dir("seed-job-fenced-target");
        let target = std::fs::canonicalize(&*target).unwrap().to_string_lossy().into_owned();
        let (shared, recorded) = idle_shared("seed-job-fenced-target");
        {
            let mut state = shared.lock();
            state.building.insert(target.clone());
            state.fences.fence(&target, FenceKind::Release, None).unwrap();
        }
        let result = seed_job_with(&shared, &job(Some("/s"), &target), |_, _, _| panic!("seed called"),
            |_, _| panic!("register called"), |_| panic!("common_dir called"));
        shared.lock().fences.release_all();
        assert_eq!(result, Err(WatchSyncError::Failed(format!("the index of {target} is being removed"))));
        let logged = format!("Could not seed {target} from /s: the index of {target} is being removed");
        assert_eq!(recorded.logs.all(), vec![logged]);
        cleared(&shared, &target);
    }

    #[test]
    fn zit_registration_error_is_logged_once_and_building_is_cleared() {
        let (shared, recorded) = idle_shared("seed-job-registration-error");
        shared.lock().building.insert("/t".into());
        let result = seed_job_with(&shared, &job(Some("/s"), "/t"), |_, _, _| {
            Ok(SeedResult { method: SeedMethod::Copy, nonce: "n1".into() })
        }, |_, _| Err(std::io::Error::other("registry unavailable")), |_| None);
        assert_eq!(result, Err(WatchSyncError::Failed("registering the seeded index of /t: registry unavailable".into())));
        assert_eq!(
            recorded.logs.all(),
            vec!["Could not seed /t from /s: registering the seeded index of /t: registry unavailable"]
        );
        cleared(&shared, "/t");
    }

    #[test]
    fn zit_missing_source_refuses_before_seed_and_clears_building() {
        let (shared, recorded) = idle_shared("seed-job-no-source");
        shared.lock().building.insert("/t".into());
        let result = seed_job_with(&shared, &job(None, "/t"), |_, _, _| panic!("seed called"),
            |_, _| panic!("register called"), |_| panic!("common_dir called"));
        assert_eq!(result, Err(WatchSyncError::Failed("a seed job names no source".into())));
        assert_eq!(recorded.logs.all(), vec!["Could not seed /t: a seed job names no source"]);
        cleared(&shared, "/t");
    }

    #[test]
    fn zit_a_target_that_already_has_an_index_fails_without_a_log() {
        let (shared, recorded) = idle_shared("seed-job-target-taken");
        shared.lock().building.insert("/t".into());
        let result = seed_job_with(&shared, &job(Some("/s"), "/t"), |_, _, _| {
            Err(SeedError::TargetTaken(PathBuf::from("/t")))
        }, |_, _| panic!("register called"), |_| None);
        assert_eq!(result, Err(WatchSyncError::Failed("/t already has an index".into())));
        assert!(recorded.logs.all().is_empty(), "logged: {:?}", recorded.logs.all());
        cleared(&shared, "/t");
    }
}
