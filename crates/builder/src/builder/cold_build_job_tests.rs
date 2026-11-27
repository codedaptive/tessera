use std::cell::Cell;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use super::builder_test_support::{has_node, idle_shared, idle_shared_with, node_id, repo, search_ids, write, OtherProcess};
use super::cold_build_job::{cold_build_job, job_with};
use ::index::COLD_BUILD_FILES_PER_BATCH;
use ::repo_state::git::temp_dir;
use super::FenceKind;
use ::host_lock::writer::{read_writer_lock, release_writer_lock, try_acquire_writer_lock, WriterAcquire};
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::store::location::database_path;
use ::store::StoreError;
use ::index::new_index_result;
use ::index::ProjectIndexError;
use ::watch_sync::WatchSyncError;
use ::search::search::corpus::search_sidecar_path;

#[test]
fn rit_a_cold_build_indexes_the_root_and_lets_rebuild_pid_go() {
    let root = repo("cold-build-repo");
    let (shared, _) = idle_shared("cold-build");
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(key.clone());
    assert_eq!(cold_build_job(&shared, &key), Ok(()));
    assert!(has_node(&root, "src/a.rs", "a"));
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    let state = shared.lock();
    assert!(state.building.is_empty() && state.failed_builds.is_empty());
}

#[test]
fn rit_a_failed_build_is_remembered_so_ensure_answers_none() {
    let root = repo("cold-build-failed-repo");
    let (shared, _) = idle_shared("cold-build-failed");
    // A folder where the index file should be: the store cannot open it, so the build fails.
    std::fs::create_dir_all(database_path(&root)).unwrap();
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(key.clone());
    assert!(matches!(cold_build_job(&shared, &key), Err(WatchSyncError::Failed(_))));
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    let state = shared.lock();
    assert!(state.building.is_empty() && state.failed_builds.contains(&key));
}

#[test]
fn rit_a_cold_build_rebuilds_the_search_sidecar_beside_the_index() {
    let root = repo("cold-build-search-repo");
    let (shared, recorded) = idle_shared("cold-build-search");
    let key = root.to_string_lossy().into_owned();
    assert_eq!(cold_build_job(&shared, &key), Ok(()));
    assert!(search_sidecar_path(&database_path(&root)).is_file());
    assert_eq!(search_ids(&root, "a").map(|ids| ids.contains(&node_id(&root, "src/a.rs", "a"))), Some(true));
    assert!(recorded.logs.all().iter().all(|line| !line.contains("search sidecar")), "{:?}", recorded.logs.all());
}

#[test]
fn rit_a_sidecar_that_cannot_open_leaves_the_build_done_and_logs_the_warning() {
    let root = repo("cold-build-search-blocked-repo");
    let (shared, recorded) = idle_shared("cold-build-search-blocked");
    // A folder where the sidecar file should be: SQLite cannot open it.
    std::fs::create_dir_all(search_sidecar_path(&database_path(&root))).unwrap();
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(key.clone());
    assert_eq!(cold_build_job(&shared, &key), Ok(()));
    assert!(has_node(&root, "src/a.rs", "a"));
    let logs = recorded.logs.all();
    let warned = format!("{key}: search sidecar: open failed");
    assert!(logs.iter().any(|line| line.starts_with(&warned)), "{logs:?}");
    assert!(shared.lock().failed_builds.is_empty());
}

#[test]
fn cold_builds_write_the_stores_bulk_bound_per_transaction() {
    assert_eq!(COLD_BUILD_FILES_PER_BATCH, 200);
}

#[test]
fn rit_scan_config_cold_build_skips_what_the_root_config_excludes() {
    let root = repo("cold-build-scan-config-repo");
    write(&root, "src/skip.rs", "pub fn skip() {}\n");
    write(&root, "codegraph.json", r#"{"exclude":["src/skip.rs"]}"#);
    let (shared, _) = idle_shared("cold-build-scan-config");
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(key.clone());
    assert_eq!(cold_build_job(&shared, &key), Ok(()));
    assert!(has_node(&root, "src/a.rs", "a"));
    assert!(!has_node(&root, "src/skip.rs", "skip"), "the root's exclude keeps the file out of the cold build");
}

#[test]
fn rit_a_cold_build_gives_the_shared_build_a_30_s_writer_timeout_not_the_short_sync_one() {
    let root = repo("cold-build-busy-timeout-repo");
    let (shared, _) = idle_shared_with("cold-build-busy-timeout", |options| {
        options.timing.store_busy_timeout = Duration::from_millis(250);
    });
    let key = root.to_string_lossy().into_owned();
    let mut seen: Option<(Duration, PathBuf, usize)> = None;
    let built = job_with(&shared, &key, |_| None, |_| {}, |_, db_path, options, store_busy_timeout, _, _| {
        seen = Some((store_busy_timeout, db_path.to_path_buf(), options.files_per_batch));
        let mut result = new_index_result(0, 0.0);
        result.success = true;
        Ok(result)
    });
    assert_eq!(built, Ok(()));
    let (store_busy_timeout, db_path, files_per_batch) = seen.expect("the shared build ran");
    // A literal, not a constant: `Store::open_writer`'s writer policy, not the hold's configured 250 ms.
    assert_eq!(store_busy_timeout, Duration::from_secs(30));
    assert_eq!(db_path, database_path(&root));
    assert_eq!(files_per_batch, COLD_BUILD_FILES_PER_BATCH);
}

#[test]
fn rit_the_seam_leaves_rebuild_pid_released_and_classifies_a_failed_build() {
    let root = repo("cold-build-seam-failed-repo");
    let (shared, recorded) = idle_shared("cold-build-seam-failed");
    let key = root.to_string_lossy().into_owned();
    shared.lock().building.insert(key.clone());
    let mut held_during = false;
    let built = job_with(&shared, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
        held_during = read_writer_lock(&root, REBUILD_LOCK_FILE).is_some();
        Err(ProjectIndexError { error: StoreError::ReadOnly, warnings: vec!["discard failed".into()] })
    });
    assert!(matches!(built, Err(WatchSyncError::Failed(_))), "{built:?}");
    assert!(held_during, "the shared build runs with rebuild.pid taken");
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    assert!(matches!(
        try_acquire_writer_lock(&root, "cold-build", REBUILD_LOCK_FILE),
        Ok(WriterAcquire::Acquired { .. })
    ));
    release_writer_lock(&root, REBUILD_LOCK_FILE);
    let warned = format!("{}: discard failed", root.display());
    assert!(recorded.logs.all().contains(&warned), "{:?}", recorded.logs.all());
    let state = shared.lock();
    assert!(!state.building.contains(&key));
    assert!(state.failed_builds.contains(&key));
}

// Fork cold-build.ts:107-117 (4fdda779): the delay comes after `rebuild.pid` is taken and before the database is created.
#[test]
fn rit_the_delay_waits_after_rebuild_pid_is_taken_and_before_the_database_is_built() {
    let root = repo("cold-build-delay-order-repo");
    let (shared, _) = idle_shared("cold-build-delay-order");
    let key = root.to_string_lossy().into_owned();
    let composed = Cell::new(false);
    let waits = Cell::new(0);
    let seen_delay = Cell::new(None);
    let seen_in_wait: Cell<Option<(bool, bool, bool)>> = Cell::new(None);
    let built = job_with(
        &shared,
        &key,
        |name| (name == "CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS").then(|| "25".to_string()),
        |delay| {
            waits.set(waits.get() + 1);
            seen_delay.set(Some(delay));
            seen_in_wait.set(Some((
                read_writer_lock(&root, REBUILD_LOCK_FILE).is_some(),
                composed.get(),
                database_path(&root).exists(),
            )));
        },
        |_, _, _, _, _, _| {
            composed.set(true);
            let mut result = new_index_result(0, 0.0);
            result.success = true;
            Ok(result)
        },
    );
    assert_eq!(built, Ok(()));
    assert_eq!(waits.get(), 1, "the wait runs once");
    assert_eq!(seen_delay.get(), Some(Duration::from_millis(25)));
    assert!(composed.get(), "the build runs after waiting");
    assert_eq!(seen_in_wait.get(), Some((true, false, false)), "rebuild.pid held, nothing built yet");
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None, "rebuild.pid released after");
}

#[test]
fn rit_an_unset_knob_never_sleeps_and_the_build_still_runs() {
    let root = repo("cold-build-delay-unset-repo");
    let (shared, _) = idle_shared("cold-build-delay-unset");
    let key = root.to_string_lossy().into_owned();
    let slept = Cell::new(false);
    let composed = Cell::new(false);
    let built = job_with(&shared, &key, |_| None, |_| slept.set(true), |_, _, _, _, _, _| {
        composed.set(true);
        let mut result = new_index_result(0, 0.0);
        result.success = true;
        Ok(result)
    });
    assert_eq!(built, Ok(()));
    assert!(!slept.get());
    assert!(composed.get());
}

#[test]
fn a_fenced_root_never_runs_the_delay() {
    let root = repo("cold-build-delay-fenced-repo");
    let (shared, _) = idle_shared("cold-build-delay-fenced");
    let key = root.to_string_lossy().into_owned();
    shared.lock().fences.fence(&key, FenceKind::Index, None).unwrap();
    let looked_up = Cell::new(false);
    let waited = Cell::new(false);
    let composed = Cell::new(false);
    let built = job_with(
        &shared,
        &key,
        |name| {
            looked_up.set(true);
            (name == "CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS").then(|| "25".to_string())
        },
        |_| waited.set(true),
        |_, _, _, _, _, _| {
            composed.set(true);
            Ok(new_index_result(0, 0.0))
        },
    );
    assert_eq!(
        built,
        Err(WatchSyncError::Failed("the cold build was not started: an index rebuild holds the root".into()))
    );
    assert!(!looked_up.get(), "a fenced root never reads the knob");
    assert!(!waited.get(), "a fenced root never waits");
    assert!(!composed.get(), "nor builds");
    shared.lock().fences.release_all();
}

// Fork seed-host.ts:81-83.
#[test]
fn a_fenced_cold_build_is_refused_keeping_the_fence_and_not_marked_failed() {
    let root = repo("fenced-cold-build-repo");
    let (shared, _) = idle_shared("fenced-cold-build");
    let key = root.to_string_lossy().into_owned();
    {
        let mut state = shared.lock();
        state.building.insert(key.clone());
        state.fences.fence(&key, FenceKind::Index, None).unwrap();
    }
    assert_eq!(
        cold_build_job(&shared, &key),
        Err(WatchSyncError::Failed("the cold build was not started: an index rebuild holds the root".into()))
    );
    assert!(!database_path(&root).is_file(), "nothing was built");
    let mut state = shared.lock();
    assert!(state.building.is_empty(), "the root stops counting as building");
    assert!(state.failed_builds.is_empty(), "a refusal is not a failed build");
    assert!(state.fences.is_fenced(&root), "the lease is kept");
    let lock = read_writer_lock(&root, REBUILD_LOCK_FILE).map(|lock| (lock.pid, lock.mode));
    assert_eq!(lock, Some((std::process::id(), "rebuild".to_string())), "the fence's rebuild.pid is untouched");
    state.fences.release_all();
}

mod integration {
    use super::*;

    #[test]
    fn rit_a_build_another_process_is_running_is_contention_not_a_failed_build() {
        let root = repo("cold-build-busy-repo");
        let other = OtherProcess::start();
        let (shared, _) = idle_shared("cold-build-busy");
        other.holds(&root, REBUILD_LOCK_FILE);
        let key = root.to_string_lossy().into_owned();
        shared.lock().building.insert(key.clone());
        assert_eq!(
            cold_build_job(&shared, &key),
            Err(WatchSyncError::LockUnavailable("another process holds rebuild.pid".into()))
        );
        let state = shared.lock();
        assert!(state.building.is_empty() && state.failed_builds.is_empty(), "a later ensure asks again");
    }

    // Fork seed-host.ts:75-80: the job runs the admission again when it starts; a refusal is not a failed build.
    #[test]
    fn a_cold_build_of_the_home_directory_is_refused_before_anything_is_written_and_not_marked_failed() {
        let root = repo("cold-build-home-repo");
        let home = root.to_string_lossy().into_owned();
        let (shared, _) = idle_shared_with("cold-build-home", |options| {
            options.env = Arc::new(move |name: &str| (name == "HOME").then(|| home.clone()));
        });
        let key = root.to_string_lossy().into_owned();
        shared.lock().building.insert(key.clone());
        let composed = Cell::new(false);
        let built = job_with(&shared, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
            composed.set(true);
            Ok(new_index_result(0, 0.0))
        });
        assert_eq!(built, Err(WatchSyncError::Failed("the cold build was not started: your home directory".into())));
        assert!(!composed.get(), "nothing was built");
        let entries: Vec<_> = std::fs::read_dir(&*root).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(entries, ["src"], "nothing was written into the root, no index folder nor rebuild.pid");
        let state = shared.lock();
        assert!(state.building.is_empty(), "the root stops counting as building");
        assert!(state.failed_builds.is_empty(), "a refusal is not a failed build");
    }

    // Fork seed-host.ts:79 and seed.ts:801-803 (4fdda779): a root queued as a plain directory is refused when it is
    // inside git by the time its job starts; a refusal is not a failed build.
    #[test]
    fn a_plain_root_that_gained_git_before_its_job_starts_is_refused_before_anything_is_written_and_not_marked_failed() {
        let root = repo("cold-build-gained-git-repo");
        let (shared, _) = idle_shared("cold-build-gained-git");
        let key = root.to_string_lossy().into_owned();
        {
            let mut state = shared.lock();
            state.building.insert(key.clone());
            state.plain_cold_builds.insert(key.clone());
        }
        std::fs::create_dir(root.join(".git")).unwrap();
        let composed = Cell::new(false);
        let built = job_with(&shared, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
            composed.set(true);
            Ok(new_index_result(0, 0.0))
        });
        let refused = format!("the cold build was not started: {key} is now inside a git repository");
        assert_eq!(built, Err(WatchSyncError::Failed(refused)));
        assert!(!composed.get(), "nothing was built");
        let mut entries: Vec<_> = std::fs::read_dir(&*root).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        entries.sort();
        assert_eq!(entries, [".git", "src"], "nothing was written into the root, no index folder nor rebuild.pid");
        let state = shared.lock();
        assert!(state.building.is_empty(), "the root stops counting as building");
        assert!(state.failed_builds.is_empty(), "a refusal is not a failed build");
        assert!(state.plain_cold_builds.is_empty(), "the job took its plain mark");
    }

    // Fork seed-host.ts:75-80: a root swapped for a link since it was queued is refused, and its queued key, not the
    // link's target, stops counting as building.
    #[cfg(unix)]
    #[test]
    fn a_root_swapped_for_a_link_before_its_job_starts_is_refused_and_its_queued_key_stops_building() {
        let queued = temp_dir("cold-build-moved-queued");
        let target = repo("cold-build-moved-target");
        let key = queued.to_string_lossy().into_owned();
        let (shared, _) = idle_shared("cold-build-moved");
        shared.lock().building.insert(key.clone());
        std::fs::remove_dir(&*queued).unwrap();
        std::os::unix::fs::symlink(&*target, &*queued).unwrap();
        let composed = Cell::new(false);
        let built = job_with(&shared, &key, |_| None, |_| {}, |_, _, _, _, _, _| {
            composed.set(true);
            Ok(new_index_result(0, 0.0))
        });
        let target_path = target.to_string_lossy().into_owned();
        let refused = format!(
            "the cold build was not started: {key} now resolves to {target_path}, not {key} as when the build was approved"
        );
        assert_eq!(built, Err(WatchSyncError::Failed(refused)));
        assert!(!composed.get(), "nothing was built");
        let entries: Vec<_> = std::fs::read_dir(&*target).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(entries, ["src"], "nothing was written into the target, no index folder nor rebuild.pid");
        let state = shared.lock();
        assert!(state.building.is_empty(), "the queued key stops counting as building");
        assert!(state.failed_builds.is_empty(), "a refusal is not a failed build");
    }
}
