//! Tests of `discard_abandoned_root`. They write real lock files and a real SQLite database, so they are ZITs.

mod integration {
    use std::path::Path;

    use super::super::builder_test_support::idle_shared;
    use super::super::discard_abandoned_root::discard_abandoned_root;
    use super::super::hold::Hold;
    use super::super::root_key::root_key;
    use super::super::service_shared::ServiceShared;
    use super::super::FenceKind;
    use ::host_lock::writer::{writer_pid_path, REBUILD_LOCK_FILE};
    use ::index::INDEX_STATE_KEY;
    use ::repo_state::git::temp_dir;
    use ::shared::test_pids::dead_pid;
    use ::store::location::database_path;
    use ::store::Store;

    /// Makes `root` a checkout whose build was killed: a `.git` entry, an index left at "indexing" and a `rebuild.pid`
    /// naming a dead process.
    fn killed_build(root: &Path) {
        std::fs::create_dir_all(root.join(".git")).unwrap();
        let store = Store::open_writer(&database_path(root)).unwrap();
        store.set_metadata(INDEX_STATE_KEY, "indexing", 1).unwrap();
        store.close().unwrap();
        let record = format!("{{\"pid\":{},\"mode\":\"rebuild\",\"startedAt\":1}}\n", dead_pid());
        std::fs::write(writer_pid_path(root, REBUILD_LOCK_FILE), record).unwrap();
    }

    #[test]
    fn zit_discard_abandoned_root_refuses_what_this_builder_holds() {
        // (row, what this builder has on the root, discarded: the answer, the database gone and the one log line,
        // the key still in `building` after the call: only the caller's own entry, never the call's marker)
        let rows: [(&str, fn(&ServiceShared, &Path), bool, bool); 4] = [
            ("nothing", |_, _| {}, true, false),
            ("held", |shared, root| {
                shared.lock().holds.insert(root_key(root), Hold::opening(1));
            }, false, false),
            ("building", |shared, root| {
                shared.lock().building.insert(root_key(root));
            }, false, true),
            ("fenced", |shared, root| shared.lock().fences.fence(&root_key(root), FenceKind::Index, None).unwrap(), false, false),
        ];
        let mut failed = Vec::new();
        for (row, (name, setup, expected, building)) in rows.into_iter().enumerate() {
            let root = temp_dir(&format!("discard-abandoned-root-{row}"));
            killed_build(&root);
            let (shared, recorded) = idle_shared(&format!("discard-abandoned-root-{row}"));
            setup(&shared, &root);
            let guard = discard_abandoned_root(&shared, &root);
            let got = guard.is_some();
            drop(guard);
            let gone = !database_path(&root).exists();
            let line = format!("Discarded the unfinished index of {} (its build was killed).", root.display());
            let logged = recorded.logs.all() == vec![line];
            let still_building = shared.lock().building.contains(&root_key(&root));
            // No row leaves its `discarding` marker behind.
            let still_discarding = !shared.lock().discarding.is_empty();
            shared.lock().fences.release_all();
            let want = (expected, expected, expected, building, false);
            let have = (got, gone, logged, still_building, still_discarding);
            if have != want {
                failed.push(format!("{name}: expected (answer, gone, logged, building, discarding) {want:?}, got {have:?}"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }

    #[test]
    fn zit_discard_hands_lock_to_seed_queue() {
        let root = temp_dir("discard-seed-handoff");
        killed_build(&root);
        let (shared, _recorded) = idle_shared("discard-seed-handoff");
        let key = root_key(&root);
        let mut guard = discard_abandoned_root(&shared, &root).expect("discard succeeds");
        assert!(!guard.building.contains(&key));
        assert!(!guard.discarding.contains(&key));

        let (attempted, attempt) = std::sync::mpsc::channel();
        let (acquired, acquisition) = std::sync::mpsc::channel();
        let other = shared.clone();
        let other_key = key.clone();
        let waiter = std::thread::spawn(move || {
            attempted.send(other.state.try_lock().is_err()).unwrap();
            let state = other.lock();
            acquired.send(state.building.contains(&other_key)).unwrap();
        });
        assert!(attempt.recv().unwrap(), "the returned guard must keep the service locked");
        assert!(matches!(acquisition.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)));
        super::super::queue_seed::queue_seed(&shared, &mut guard, &key, &root).unwrap();
        drop(guard);
        assert!(acquisition.recv().unwrap(), "the waiting caller must see the seed queued");
        waiter.join().unwrap();
        assert!(shared.lock().building.contains(&key));
    }
}
