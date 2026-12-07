use super::engine_test_support::hand_store;
use super::job_mark::JobMark;
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;
use ::store::{IndexCompletion, Store, StoreBatch};

/// A store whose completion reads `before`.
fn seeded(name: &str, before: IndexCompletion) -> (TestDir, Store) {
    let (dir, store) = match before {
        IndexCompletion::Unrecorded => {
            let dir = temp_dir(name);
            let store = Store::open_writer(&dir.join("index.db")).unwrap();
            (dir, store)
        }
        _ => hand_store(name, &[], &[]),
    };
    if before == IndexCompletion::Incomplete {
        store.begin_index_job(1).unwrap();
    }
    (dir, store)
}

#[test]
fn job_mark_sets_the_mark_once_for_a_sync_that_owns_its_job_and_writes_or_must_finish_the_index() {
    use IndexCompletion::{Complete, Incomplete, Unrecorded};
    // (row, completion before, job_step, the `mark` calls' `writes`,
    //  set after open, set after the calls, completion after them, completion after a finish and a call with a write)
    #[rustfmt::skip]
    let rows: [(&str, IndexCompletion, bool, &[bool], bool, bool, IndexCompletion, IndexCompletion); 8] = [
        ("complete, owned, a write follows: marked", Complete, false, &[true], false, true, Incomplete, Complete),
        ("complete, owned, nothing to write: no mark", Complete, false, &[false, false], false, false, Complete, Incomplete),
        ("complete, owned, called again after marking: still once",
            Complete, false, &[false, true, true], false, true, Incomplete, Complete),
        ("unrecorded, owned: marked at open with no row", Unrecorded, false, &[], true, true, Incomplete, Complete),
        ("incomplete, owned: marked at open with no row", Incomplete, false, &[false], true, true, Incomplete, Complete),
        ("complete, a step: never marked", Complete, true, &[true, true], false, false, Complete, Complete),
        ("unrecorded, a step: never marked", Unrecorded, true, &[true], false, false, Unrecorded, Complete),
        ("incomplete, a step: not marked by it", Incomplete, true, &[true], false, false, Incomplete, Complete),
    ];
    for (i, (row, before, job_step, calls, opened, set, marked, after)) in rows.into_iter().enumerate() {
        let name = format!("job-mark-{i}");
        let (_dir, store) = seeded(&name, before);
        assert_eq!(store.completion().unwrap(), before, "{row}: the seed");
        let mut mark = JobMark::open(&store, 5, job_step).unwrap();
        assert_eq!(mark.is_set(), opened, "{row}: after open");
        for writes in calls {
            mark.mark(*writes).unwrap();
        }
        assert_eq!(mark.is_set(), set, "{row}: after the calls");
        assert_eq!(store.completion().unwrap(), marked, "{row}");
        store.finish_index_job(&StoreBatch::default(), &[], 6).unwrap();
        mark.mark(true).unwrap();
        assert_eq!(store.completion().unwrap(), after, "{row}: a mark set once is not set again");
    }
}

mod integration {
    use super::*;
    use crate::{INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};

    #[test]
    fn job_mark_owe_git_clear_clears_the_git_state_only_under_a_mark_or_in_a_step() {
        use IndexCompletion::{Complete, Incomplete};
        // (row, completion before, job_step, `mark(true)` after the owe,
        //  cleared and owed right after the owe, cleared and owed at the end)
        #[rustfmt::skip]
        let rows: [(&str, IndexCompletion, bool, bool, (bool, bool), (bool, bool)); 4] = [
            ("owed, then marked: cleared after the mark", Complete, false, true, (false, true), (true, false)),
            ("owed when already set: cleared at once", Incomplete, false, false, (true, false), (true, false)),
            ("a step: cleared at once", Complete, true, false, (true, false), (true, false)),
            ("never marked: still owed, the keys untouched", Complete, false, false, (false, true), (false, true)),
        ];
        for (i, (row, before, job_step, marks, after_owe, at_end)) in rows.into_iter().enumerate() {
            let (_dir, store) = seeded(&format!("job-mark-owe-{i}"), before);
            store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
            store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"old","paths":[]}"#, 1).unwrap();
            let cleared = || store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref() == Some("")
                && store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref() == Some("");
            let mut mark = JobMark::open(&store, 5, job_step).unwrap();
            mark.owe_git_clear().unwrap();
            assert_eq!((cleared(), mark.git_clear_owed()), after_owe, "{row}: after the owe");
            if marks {
                mark.mark(true).unwrap();
                assert_eq!(store.completion().unwrap(), Incomplete, "{row}: the mark comes with the clear");
            }
            assert_eq!((cleared(), mark.git_clear_owed()), at_end, "{row}: at the end");
        }
    }
}
